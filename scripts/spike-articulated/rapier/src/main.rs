//! The Rapier arm of the physics comparison (plan phase 8, step 1): builds the test fly of
//! `../spec.json`, runs the tests of `../PROTOCOL.md` at every step length and writes
//! `../results/rapier.json`.
//!
//!     cargo run --release                 everything; writes the result file (about 15
//!                                         minutes, nearly all of it the speed test)
//!     cargo run --release -- check        the kinematic checks only
//!     cargo run --release -- one --dt 0.001 [engine flags]
//!                                         stand and step for one setting, printed
//!     cargo run --release -- hash --dt 0.001 [engine flags]
//!                                         the final-state hash of the step test (used by
//!                                         the repeat test as the other process)
//!     cargo run --release -- time --dt 0.001 [--flies N] [--steps N] [engine flags]
//!                                         microseconds per step per fly, both ways of
//!                                         holding many flies
//!     cargo run --release -- trace --dt 0.001 [--seconds F] [--every N] [engine flags]
//!                                         the step test printed step by step, for looking
//!
//! Engine flags (each a Rapier setting; without them, `chosen()` below):
//!     --servo motor|spring|explicit   --static-hz F   --static-zeta F   --iters N
//!     --pgs N   --stab N   --limits true|false   --default-damping true|false
//!     --recycling true|false   --sleep true|false
// With the `f64` feature, Rapier's double-precision crate under the usual name.
#[cfg(feature = "f64")]
extern crate rapier3d_f64 as rapier3d;

mod fly;
mod spec;
mod tests;

use fly::{Engine, Servo};
use serde_json::{json, Value};
use spec::Spec;
use std::collections::HashMap;
use std::path::PathBuf;

/// The settings the reported runs use. Every difference from `Engine::rapier_defaults()` is
/// written to the result file.
fn chosen() -> Engine {
    Engine {
        servo: Servo::Spring,
        static_hz: 6000.0,
        static_zeta: 10.0,
        solver_iters: 4,
        pgs_iters: 1,
        stab_iters: 1,
        limits: true,
        default_damping: false,
        recycling: true,
        sleep: false,
    }
}

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn flags(args: &[String]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut i = 0;
    while i < args.len() {
        let key = args[i].trim_start_matches("--").to_string();
        let value = args.get(i + 1).cloned().unwrap_or_else(|| panic!("--{key} needs a value"));
        map.insert(key, value);
        i += 2;
    }
    map
}

fn engine_from(flags: &HashMap<String, String>) -> Engine {
    let mut e = chosen();
    for (k, v) in flags {
        match k.as_str() {
            "servo" => e.servo = Servo::parse(v),
            "static-hz" => e.static_hz = v.parse().unwrap(),
            "static-zeta" => e.static_zeta = v.parse().unwrap(),
            "iters" => e.solver_iters = v.parse().unwrap(),
            "pgs" => e.pgs_iters = v.parse().unwrap(),
            "stab" => e.stab_iters = v.parse().unwrap(),
            "limits" => e.limits = v.parse().unwrap(),
            "default-damping" => e.default_damping = v.parse().unwrap(),
            "recycling" => e.recycling = v.parse().unwrap(),
            "sleep" => e.sleep = v.parse().unwrap(),
            "dt" | "flies" | "seconds" | "every" | "steps" => {}
            other => panic!("unknown flag --{other}"),
        }
    }
    e
}

fn hex(h: u64) -> String {
    format!("{h:016x}")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let spec = Spec::load(&here().join("../spec.json"));
    let command = args.first().map(String::as_str).unwrap_or("all");
    let fl = flags(args.get(1..).unwrap_or(&[]));
    let eng = engine_from(&fl);
    let dt = || -> f64 { fl.get("dt").expect("--dt").parse().unwrap() };
    match command {
        "all" => all(&spec, &eng),
        "check" => println!("{}", serde_json::to_string_pretty(&tests::kinematic_checks(&spec, &eng)).unwrap()),
        "hash" => println!("{}", hex(tests::step_hash(&spec, &eng, dt()))),
        "one" => {
            let stand = tests::stand(&spec, &eng, dt());
            let (step, hash) = tests::step(&spec, &eng, dt());
            let out = json!({"dt": dt(), "engine": eng.describe(), "stand": stand, "step": step, "hash": hash.map(hex)});
            println!("{}", serde_json::to_string_pretty(&out).unwrap());
        }
        "time" => {
            let flies: usize = fl.get("flies").map(|v| v.parse().unwrap()).unwrap_or(1);
            let steps: usize = fl
                .get("steps")
                .map(|v| v.parse().unwrap())
                .unwrap_or(tests::step_test_steps(&spec, dt()));
            for one_world in [false, true] {
                let t = tests::time_step_test(&spec, &eng, dt(), flies, one_world, steps, 3);
                println!(
                    "dt {} flies {flies} steps {steps} one_world {one_world}: {:.2} us per step per fly, all up {}, hash {}",
                    dt(),
                    t.us_per_step_per_fly,
                    t.all_up,
                    hex(t.hash)
                );
            }
        }
        "trace" => {
            let seconds: f64 = fl.get("seconds").map(|v| v.parse().unwrap()).unwrap_or(0.05);
            let every: usize = fl.get("every").map(|v| v.parse().unwrap()).unwrap_or(1);
            tests::trace(&spec, &eng, dt(), seconds, every);
        }
        other => panic!("unknown command {other}"),
    }
}

/// Steps timed for 10 and for 100 flies. The whole step test for 100 flies at 0.1 ms would
/// take most of an hour for the three runs; the cost of a step does not depend on where in
/// the test it is (see `us_per_step_1_first_half_second`, which is standing only).
const MANY_FLY_STEPS: usize = 1000;

fn round2(x: f64) -> Value {
    json!((x * 100.0).round() / 100.0)
}

/// Other settings measured next to the reported ones, so that what is said about them in the
/// notes is a number in the file: (what, flags, step lengths).
fn alternatives() -> Vec<(&'static str, Vec<(&'static str, &'static str)>, Vec<f64>)> {
    let all = vec![0.001, 0.0005, 0.0002, 0.0001];
    vec![
        (
            "servo as Rapier's joint motor (force-based, max force = torque limit): the only way that enforces the limit",
            vec![("servo", "motor")],
            all.clone(),
        ),
        (
            "joint motor with 16 PGS iterations per substep",
            vec![("servo", "motor"), ("pgs", "16")],
            all.clone(),
        ),
        (
            "servo as an explicit clamped torque on the two bodies of each joint",
            vec![("servo", "explicit")],
            all.clone(),
        ),
        (
            "one solver iteration: a single substep of the whole step",
            vec![("iters", "1")],
            all.clone(),
        ),
        (
            "eight solver iterations: substeps of dt/8",
            vec![("iters", "8")],
            vec![0.001],
        ),
        (
            "no stabilization (unbiased) sweep",
            vec![("stab", "0")],
            vec![0.001],
        ),
        (
            "contact softness left at Rapier's default 60 Hz",
            vec![("static-hz", "60")],
            vec![0.001, 0.0001],
        ),
        ("contact softness 600 Hz", vec![("static-hz", "600")], vec![0.001, 0.0001]),
        ("contact softness 2000 Hz", vec![("static-hz", "2000")], vec![0.001, 0.0001]),
        ("contact softness 20000 Hz", vec![("static-hz", "20000")], vec![0.001, 0.0001]),
        (
            "Rapier's hard-coded multibody damping of 0.1 kept",
            vec![("default-damping", "true")],
            vec![0.0001],
        ),
        ("sleeping allowed", vec![("sleep", "true")], vec![0.0001]),
        ("no joint limits", vec![("limits", "false")], vec![0.0001]),
    ]
}

/// Everything the protocol asks for, at every step length, into `../results/rapier.json`.
fn all(spec: &Spec, eng: &Engine) {
    let started = std::time::Instant::now();
    let checks = tests::kinematic_checks(spec, eng);
    eprintln!("kinematic checks passed");
    let exe = std::env::current_exe().expect("own path");
    let mut runs = Vec::new();
    for &dt in &spec.steps {
        eprintln!("dt {dt}: stand");
        let stand = tests::stand(spec, eng, dt);
        eprintln!("dt {dt}: step");
        let (step, measured_hash) = tests::step(spec, eng, dt);

        // Speed: the step test with nothing measured, best of three, one thread.
        let whole = tests::step_test_steps(spec, dt);
        eprintln!("dt {dt}: speed, 1 fly");
        let one = tests::time_step_test(spec, eng, dt, 1, false, whole, 3);
        let standing = tests::time_step_test(spec, eng, dt, 1, false, (0.5 / dt).round() as usize, 3);
        let mut timing = serde_json::Map::new();
        timing.insert("us_per_step_1".into(), round2(one.us_per_step_per_fly));
        let mut extra = serde_json::Map::new();
        extra.insert("us_per_step_1_first_half_second".into(), round2(standing.us_per_step_per_fly));
        extra.insert("steps_timed_for_1_fly".into(), json!(whole));
        extra.insert("steps_timed_for_10_and_100_flies".into(), json!(MANY_FLY_STEPS));
        for flies in [10, 100] {
            for one_world in [true, false] {
                eprintln!("dt {dt}: speed, {flies} flies, {}", if one_world { "one world" } else { "separate worlds" });
                let t = tests::time_step_test(spec, eng, dt, flies, one_world, MANY_FLY_STEPS, 3);
                if one_world {
                    timing.insert(format!("us_per_step_per_fly_{flies}"), round2(t.us_per_step_per_fly));
                    extra.insert(format!("all_{flies}_up_at_end_one_world"), json!(t.all_up));
                } else {
                    extra.insert(format!("us_per_step_per_fly_{flies}_separate_worlds"), round2(t.us_per_step_per_fly));
                    extra.insert(format!("all_{flies}_up_at_end_separate_worlds"), json!(t.all_up));
                }
            }
        }
        timing.insert("many_flies_in".into(), json!("one world"));
        timing.insert("extra".into(), Value::Object(extra));

        // Repeat: twice more in this process, once in another.
        eprintln!("dt {dt}: repeat");
        let first = tests::step_hash(spec, eng, dt);
        let second = tests::step_hash(spec, eng, dt);
        let mut child_args = vec!["hash".to_string(), "--dt".to_string(), dt.to_string()];
        child_args.extend(std::env::args().skip(2));
        let child = std::process::Command::new(&exe).args(&child_args).output().expect("child process");
        let other = String::from_utf8_lossy(&child.stdout).trim().to_string();
        let repeat = json!({
            "same_process": first == second,
            "other_process": child.status.success() && other == hex(first),
            "extra": {
                "hash_first": hex(first),
                "hash_second": hex(second),
                "hash_other_process": other,
                // The measured step run and the timed run end in the same state too.
                "hash_of_measured_step_run": measured_hash.map(hex),
                "hash_of_timed_run": hex(one.hash),
            },
        });
        runs.push(json!({"dt": dt, "stand": stand, "step": step, "speed": Value::Object(timing), "repeat": repeat}));
    }

    let mut alts = Vec::new();
    for (what, alt_flags, dts) in alternatives() {
        let mut map: HashMap<String, String> = std::env::args().skip(2).collect::<Vec<_>>().chunks(2).map(|c| (c[0].trim_start_matches("--").to_string(), c[1].clone())).collect();
        for (k, v) in &alt_flags {
            map.insert(k.to_string(), v.to_string());
        }
        let alt = engine_from(&map);
        let flags_text: Vec<String> = alt_flags.iter().map(|(k, v)| format!("--{k} {v}")).collect();
        for dt in dts {
            eprintln!("alternative: {what}, dt {dt}");
            let stand = tests::stand(spec, &alt, dt);
            let (step, _) = tests::step(spec, &alt, dt);
            // A failed run is not timed: Rapier switches off bodies whose state went non-finite.
            let up = stand["failed"] == json!(false) && step["failed"] == json!(false);
            let cost = if up {
                round2(tests::time_step_test(spec, &alt, dt, 1, false, MANY_FLY_STEPS, 3).us_per_step_per_fly)
            } else {
                Value::Null
            };
            alts.push(json!({
                "what": what,
                "flags": flags_text.join(" "),
                "dt": dt,
                "stand": stand,
                "step": step,
                "us_per_step_1_first_1000_steps": cost,
            }));
        }
    }

    let out = json!({
        "engine": format!("Rapier ({} {}, feature enhanced-determinism; no simd8, no parallel)", if cfg!(feature = "f64") { "rapier3d-f64, double precision," } else { "rapier3d, single precision," }, rapier3d::VERSION),
        "how": HOW,
        "settings": {"used": eng.describe(), "rapier_defaults": Engine::rapier_defaults().describe()},
        "runs": runs,
        "notes": NOTES,
        "checks_before_the_tests": checks,
        "alternatives": alts,
        "host": {
            "arch": std::env::consts::ARCH,
            "os": std::env::consts::OS,
            // Other work on the machine slows the timings; this says how busy it was.
            "uptime_at_end": std::process::Command::new("uptime")
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default(),
        },
        "reproduce": "cargo run --release   (in scripts/spike-articulated/rapier; one alternative: cargo run --release -- one --dt 0.001 <flags>)",
        "wall_seconds_for_this_file": started.elapsed().as_secs_f64().round(),
    });
    let path = here().join(if cfg!(feature = "f64") { "../results/rapier-f64.json" } else { "../results/rapier.json" });
    std::fs::write(&path, serde_json::to_string_pretty(&out).unwrap() + "\n").expect("write results");
    eprintln!("wrote {}", path.display());
}

const HOW: &str = "Joint model: Rapier's reduced-coordinate multibody, one per fly: a free root (the body) and 18 \
revolute joints, 24 degrees of freedom. The joint frames are chosen so that Rapier's joint coordinates are the protocol's \
angles with the protocol's signs; this is checked against the protocol's formulas through Rapier's own forward \
kinematics before the tests (checks_before_the_tests). World units are mm, mg, s, so the spec's numbers enter \
unconverted, as f32. Masses and inertias are set from the spec; the colliders are massless. \
Integrator: Rapier's default solver. Each step is split into num_solver_iterations = 4 substeps of dt/4. In each \
substep the multibody's mass matrix and its gravity and velocity-dependent forces are rebuilt and the matrix factorised, \
the velocities are advanced (semi-implicit Euler in the joint coordinates, with joint damping and joint springs implicit \
through dt*d + dt^2*k on the mass matrix's diagonal), the contact and joint-limit constraints are solved by one projected \
Gauss-Seidel sweep with the position-error bias and one more without it, and the positions are integrated. \
Servo: Rapier's implicit joint spring of the multibody (stiffness kp, rest position = the target, set before every step) \
and its implicit joint damping (kd). That is kp*(target - q) - kd*qdot applied implicitly, WITHOUT the torque limit: \
Rapier's joint spring cannot be limited. The largest torque the servo law asked for is in each test's \
extra.servo_torque_demand_max (sampled at the end of every step); it stayed under the limit of 20000 in every reported \
run, so the limit would not have acted. The servo that does enforce the limit (Rapier's joint motor) is under \
alternatives. \
Contacts: six foot spheres and three belly spheres against a half-space at z = 0, friction 1.0 on both sides, no \
restitution, nothing else collides (collision groups). Rapier's soft contact constraint with Coulomb friction, one \
contact point per sphere. Joint limits at the spec's low and high (never reached). \
Overridden, the same at every step length: static_contact_softness.natural_frequency 60 -> 6000 Hz; the damping of 0.1 \
that Rapier puts on every angular degree of freedom of a multibody set to zero; sleeping off. Everything else is \
Rapier's default, including length_unit = 1 (one unit is one millimetre) and the iteration counts.";

const NOTES: &[&str] = &[
    "Pass and fail here are the protocol's rule only (a non-finite number, or the body's centre below 0.45 mm or above 5 mm). By that rule stand and step pass at all four step lengths with the settings used. The rule is lenient: read the numbers.",
    "At 1 ms the standing fly never comes to rest. The body keeps wobbling sideways by a few micrometres at roughly 55 Hz, creeps about 0.1 mm in 2 s, and stands 0.026 mm lower than at the other step lengths (0.833 against 0.859 to 0.860 mm) with more than twice the joint error. At 0.5, 0.2 and 0.1 ms it is at rest (kinetic energy below 1e-7, drift below 1e-5 mm). At 1 ms the walking fly also veers (heading -0.19 rad, 8 mm sideways in 3.5 s) and is slower (11.2 mm/s against 13.4 to 13.6); at the other three it walks straight to within 0.04 rad.",
    "The trouble at 1 ms is not simply too long a step. With the same 1 ms step the fly stands at rest and walks straight with 8 solver iterations (twice the cost), with 1 solver iteration (0.3 of the cost) or with the stabilization sweep switched off: see alternatives. It is Rapier's default of 4 iterations that goes wrong at 1 ms. The defaults were kept so that one setting covers every step length.",
    "Step length means something different in Rapier: with the default num_solver_iterations = 4 each step is four substeps with the multibody's dynamics rebuilt in each, so a 1 ms step is integrated at 0.25 ms. Cost per step is proportional to that count (alternatives: about 68 us at 1, 225 at 4, 440 at 8). The alternative with 1 iteration is the one to compare with an engine that takes one step per step: it passes both tests at all four step lengths, at rest when standing, at 11.8 to 13.2 mm/s.",
    "The servo is Rapier's implicit joint spring and damping, which cannot be limited, so the torque limit of 20000 is not enforced. The largest torque the servo law asked for (sampled at the end of each step) was at most about 4200 standing and about 6800 walking, a third of the limit, so the limit would not have acted. Rapier's joint motor does enforce the limit, but with default iterations the standing fly drifts (0.4 to 2.8 mm in 2 s) and at 1 ms the walking fly ends on its belly; with 16 PGS iterations per substep it stands at rest from 0.2 ms down, at 1.4 times the cost (alternatives). An explicit clamped torque fails at every step length (alternatives); the likely reason, an inference and not something the runs show, is the usual bound for an explicit damper: kd*dt = 0.01 at 0.1 ms is six times the inertia of a free tibia about its knee (0.0016).",
    "Contact softness had to be raised from Rapier's default 60 Hz to 6000 Hz. At the default the feet sink through the ground and the fly is on its belly within 0.1 s at every step length. Rapier's contact is a spring whose stiffness is scaled by the effective mass at the contact point; a foot is a 0.004 mg link on a compliant servo carrying a sixth of a 0.98 mg fly, so the default spring is far too soft for the load (this explanation is an inference from Rapier's source and from the runs, not a measurement). The needed frequency grows as the step shrinks: 600 Hz stands at 1 ms and sinks to the belly at 0.1 ms. From 2000 Hz up the results at 0.1 ms no longer change by more than about 1 percent (alternatives). With 6000 Hz the feet sink at most 0.0002 mm standing and 0.001 mm walking at 0.5 ms and below, and 0.001 and 0.004 mm at 1 ms.",
    "Rapier puts a damping of 0.1 (in world units, whatever they are) on every angular degree of freedom of a multibody, the free body included. The spec has no such damping, so it is set to zero; keeping it changes the walk at 0.1 ms by less than 1 percent (alternatives).",
    "Sleeping is switched off. With it on, the standing fly falls asleep and the kinetic energy at the end is reported as exactly zero (alternatives), which would hide what the solver leaves.",
    "Joint limits are on and never reached: without them every number is identical bit for bit, and a step costs about 12 percent less (alternatives). In Rapier a limit costs a linear solve per joint per substep even when it is not active.",
    "Speed: about 225 us per step per fly on one thread of an Apple M2 Max, the same for 1, 10 and 100 flies, in one world or in separate worlds, at every step length, standing or walking. us_per_step_1 times the whole step test; the 10 and 100 fly figures time its first 1000 steps (three runs of the whole test with 100 flies at 0.1 ms would take most of an hour), which is fair because the first half second, standing only, costs the same per step as the whole test (speed.extra). The protocol's keys hold the one-world figures; separate worlds are in speed.extra. The timed loop sets the 18 servo targets and steps; world construction is outside it. Other programs were running on the machine during the timings (host.uptime_at_end).",
    "Repeat: the three hashes are equal at every step length, and so are the hashes of the measured step run and of the timed runs. Same binary, same machine only; nothing here tests another machine or another build.",
    "Walking speed is 13.4 to 13.6 mm/s at 0.5 ms and below, not 9. Inference from the gait's geometry, not a measurement: a stance foot sweeps 2*1.313*sin(0.35) = 0.90 mm in the 0.06 s of stance, and since stance is 60 percent of the cycle some tripod is always in stance, so a middle leg that does not slip carries the body at 0.90/0.06 = 15 mm/s; the front and hind legs, at 50 degrees to the body's axis, sweep 0.69 mm along x, which is 11.5 mm/s. 9 mm/s is 0.90 mm times 10 Hz, which counts the stance sweep once per cycle. The measured speed lies between 11.5 and 15.",
    "Slip is about 0.5 mm per stance at every step length, and most of it is in the gait, not the engine (inference from the geometry): the front and hind feet move on arcs about vertical hip axes, 0.58 mm sideways per stance relative to the body and in opposite directions on the same side, and demand a different forward speed from the middle feet, so the feet of a tripod cannot all stay put. slip_per_stance is the horizontal path of all six foot centres between consecutive samples at both of which the foot is down (centre below 0.04 mm), from starts_at + ramp to the end, divided by the number of commanded stances in that time (198). It includes the start and end of swing, when the foot is still below 0.04 mm (about 15 percent of swing); extra.slip_per_stance_counting_only_commanded_stance leaves those out.",
    "The fly stands at 0.860 mm, not 0.870. The exact height from the protocol's formulas is 0.8696 mm; the other 0.010 mm is the servos giving under the load (joint error 0.013 rad), not the feet sinking (less than 0.001 mm).",
    "Conventions that the protocol leaves open: the start height is the rounded 0.870 + 0.05 = 0.920 mm; the servo target for a step is the protocol's formula at the time at the start of that step; samples are taken after each step; joint error is against the target of the step just taken; tilt is the angle between the body's z axis and the world's; drift is the horizontal distance between the body's centre at the start and at the end (the largest during the run is in extra).",
    "The velocity Rapier reports for a body of a multibody after a step is one substep old: in the free fall of the first 1 ms step the body's reported speed is 7.36 mm/s where g*dt is 9.81, while its position is the right one for four substeps of gravity (seen with the trace command). kinetic_end and the hashes use these reported velocities; the servo torque demand uses the multibody's own joint velocities, which are current. In Rapier's source the multibody's velocities are copied to its bodies at the end of every substep but the last (integrate_multibody_positions), which fits.",
    if cfg!(feature = "f64") { "Double precision: this is rapier3d-f64. The single-precision build is in rapier.json." } else { "Single precision: rapier3d is f32 (rapier3d-f64 is a separate crate and was not measured). A standard deviation of the height of exactly 0 means every sample of the last second was the same f32." },
    "Rapier's speed cap (normalized_max_linear_velocity, 400 mm/s in these units) and its cap on the speed at which penetration is pushed out (3 mm/s) were left at their defaults. Nothing in these tests moves at more than a few tens of mm/s, but a fly falling more than about 8 mm would meet the first.",
];
