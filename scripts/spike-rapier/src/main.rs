// Spike: is Rapier (rapier3d 0.36.1 / parry3d 0.31.1) a safe base for the drosophila world?
// Throwaway code; the measured answers are in results.json (written by run_all.py).
//
// What it measures, one subcommand per question:
//   det         Q1  A pile of ~300 mixed dynamic bodies (boxes, balls, capsules) in a walled
//                   arena, stepped 3000 times with velocity kicks at fixed steps. Writes an
//                   FNV-1a hash of the raw bits of every body's position, rotation, linear and
//                   angular velocity after every step (--trace FILE), so runs can be compared
//                   across repeats (--repeat N), processes, thread counts (--threads N), CPU
//                   architectures, insertion orders (--order natural|shuffled|reversed) and
//                   snapshot/restore (--snapshot-at STEP). --mm reads the same scene as
//                   millimetres / milligrams / seconds at dt = 1 ms.
//   edits       Q2  The same pile with bodies and colliders inserted, teleported, pushed by a
//                   kinematic body and removed at fixed steps; same hashing, plus probes for
//                   handle reuse and for whether sleeping bodies notice each kind of edit.
//   fly         Q3  One fly-scale articulated body (1 mg thorax + 6 legs x 3 segments of 8, 4
//                   and 1.5 micrograms, revolute joints with PD drives) standing for 2 s and
//                   tripod-stepping at 10 Hz. --formulation impulse|multibody, --units
//                   si|mm-mg-s|mm-mg-ms, --dt SECONDS, solver settings; reports drift, tilt,
//                   joint error, forward travel and wall-clock cost (--mode cost --flies N).
//   motorcheck  Q3  Diagnostic: one hinge held against gravity, both motor models, both
//                   formulations, human scale and fly scale.
//   query       Q4  Ray / shape-cast / overlap / point queries on colliders that are never
//                   stepped, and which call makes moved, inserted and removed colliders
//                   visible to queries.
//
// Exact commands (from scripts/spike-rapier/; <scratch> is any scratch directory):
//   export CARGO_TARGET_DIR=<scratch>/target-spike-rapier
//   # one build and single experiments by hand
//   cargo build --release --features parallel,enhanced-determinism
//   B=$CARGO_TARGET_DIR/release/spike-rapier
//   $B det --threads 4 --trace <scratch>/det.trace
//   $B det --snapshot-at 1234
//   $B det --mm --contact-hz 300 --static-contact-hz 600 --max-linvel 1e5
//   $B edits --snapshot-at 650
//   $B fly --formulation multibody --mb-drive spring --units mm-mg-s --dt 0.0002 \
//          --contact-hz 300 --static-contact-hz 600 --solver-iters 1
//   $B fly --formulation impulse --motor accel --kp 1e9 --kd 6e4 --solver-iters 16 \
//          --contact-hz 3000 --static-contact-hz 3000 --units mm-mg-s --dt 0.0002
//   $B motorcheck
//   $B query
//   # everything: every feature combination, arm64 and x86_64 (run under Rosetta 2)
//   rustup target add x86_64-apple-darwin
//   SPIKE_SCRATCH=<scratch> python3 run_all.py        # writes results.json (about 15 min)
//   # SPIKE_SCRATCH holds the copied binaries and traces; without it run_all.py uses
//   # <system temp dir>/drosophila-spike-rapier. CARGO_TARGET_DIR defaults to
//   # <SPIKE_SCRATCH>/target-spike-rapier.
//
// Cargo features of this crate forward to Rapier's: enhanced-determinism, parallel, simd8.
// (rapier3d 0.36.1 has no `simd-stable`: 4-lane SIMD is always on, `simd8` is the only knob.)
// Every subcommand prints one JSON object on stdout. Fixed seeds, hand-written RNG, no `rand`.

mod common;
mod det;
mod fly;
mod motorcheck;
mod query;

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let cmd = argv.get(1).map(String::as_str).unwrap_or("");
    let args = common::Args::parse(&argv[2.min(argv.len())..]);
    match cmd {
        "det" | "edits" => det::main(cmd, &args),
        "fly" => fly::main(&args),
        "query" => query::main(&args),
        "motorcheck" => motorcheck::main(&args),
        _ => {
            eprintln!("usage: spike-rapier <det|edits|fly|query|motorcheck> [--key value ...]");
            std::process::exit(2);
        }
    }
}
