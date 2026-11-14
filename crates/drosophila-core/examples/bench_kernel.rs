//! Measures the kernel on a built graph file and prints the tables that go into
//! `meta/agent/docs/benchmarks.md`.
//!
//!     cargo run --release -p drosophila-core --example bench_kernel -- <graph file>
//!         [--seconds S] [--settle S] [--repeats N] [--flies 1,2,4,8,12] [--skip-dense]
//!
//! Four fixed conditions, each on the dense and on the lazy kernel:
//!
//! - `silent`: no input.
//! - `sugar`: the 34 labellar sugar neurons at 150 events per second.
//! - `hubs`: the 100 neurons with the most outgoing edges at 150 events per second.
//! - `visual`: every photoreceptor at 150 events per second.
//!
//! Every fly settles for `--settle` simulated seconds, then `--seconds` are timed.
//! Each row carries the hash of the fly's state at the end, so a speed is tied to
//! the result it produced: two rows of the same condition and kernel must show the
//! same hash, on any machine.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use drosophila_core::data::{GraphFile, Selector};
use drosophila_core::kernel::{Fly, Kernel, Model, Network, Population};

const SEED: u64 = 2026;
const RATE: f64 = 150.0;

struct Options {
    graph: PathBuf,
    seconds: f64,
    settle: f64,
    repeats: usize,
    flies: Vec<usize>,
    dense: bool,
}

fn options() -> Options {
    let mut options = Options {
        graph: PathBuf::new(),
        seconds: 1.0,
        settle: 0.5,
        repeats: 3,
        flies: vec![1, 2, 4, 8, 12],
        dense: true,
    };
    let mut args = std::env::args().skip(1);
    let usage = "usage: bench_kernel <graph file> [--seconds S] [--settle S] [--repeats N] \
                 [--flies 1,2,4] [--skip-dense]";
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .unwrap_or_else(|| panic!("{arg} needs a value\n{usage}"))
        };
        match arg.as_str() {
            "--seconds" => options.seconds = value().parse().expect("--seconds is a number"),
            "--settle" => options.settle = value().parse().expect("--settle is a number"),
            "--repeats" => options.repeats = value().parse().expect("--repeats is a number"),
            "--flies" => {
                options.flies = value()
                    .split(',')
                    .map(|count| count.parse().expect("--flies is a list of numbers"))
                    .collect();
            }
            "--skip-dense" => options.dense = false,
            _ if options.graph.as_os_str().is_empty() => options.graph = PathBuf::from(&arg),
            _ => panic!("unexpected argument {arg}\n{usage}"),
        }
    }
    assert!(!options.graph.as_os_str().is_empty(), "{usage}");
    options
}

struct Condition {
    name: &'static str,
    driven: Vec<u32>,
}

fn conditions(file: &GraphFile) -> Vec<Condition> {
    let select = |pairs: &[(&str, Vec<&str>)]| -> Vec<u32> {
        file.neurons()
            .select(&Selector::new(pairs.iter().cloned()))
            .unwrap_or_default()
    };
    let graph = file.graph();
    let mut by_degree: Vec<u32> = (0..graph.neuron_count() as u32).collect();
    by_degree.sort_by_key(|&neuron| (std::cmp::Reverse(graph.out_edges(neuron).0.len()), neuron));
    vec![
        Condition {
            name: "silent",
            driven: Vec::new(),
        },
        Condition {
            name: "sugar",
            driven: select(&[
                ("subclass", vec!["labellar bristle"]),
                ("type", vec!["LB3b", "LB3c"]),
            ]),
        },
        Condition {
            name: "hubs",
            driven: by_degree.into_iter().take(100).collect(),
        },
        Condition {
            name: "visual",
            driven: select(&[("superclass", vec!["ol_sensory"])]),
        },
    ]
}

fn steps(model: &Model, seconds: f64) -> u64 {
    (seconds * 1000.0 / model.dt).round() as u64
}

struct Measured {
    /// Wall-clock seconds per simulated second: best of the repeats, and worst.
    best: f64,
    worst: f64,
    spikes: f64,
    delivered: f64,
    updates: f64,
    hash: u64,
}

/// Settles a fly, then times `seconds` of simulated time, `repeats` times from the
/// same settled state.
fn measure(net: &Arc<Network<f32>>, kernel: Kernel, driven: &[u32], options: &Options) -> Measured {
    let model = net.model();
    let mut settled = Fly::new(Arc::clone(net), kernel, SEED);
    for &neuron in driven {
        settled.drive(neuron, RATE).expect("the rate is valid");
    }
    settled
        .advance(steps(model, options.settle))
        .expect("settling runs");
    let timed = steps(model, options.seconds);

    let mut walls = Vec::new();
    let mut last = None;
    for _ in 0..options.repeats.max(1) {
        let mut fly = settled.clone();
        fly.readout_mut().clear_counts();
        let before = fly.stats();
        let started = Instant::now();
        fly.advance(timed).expect("the timed run runs");
        walls.push(started.elapsed().as_secs_f64() / options.seconds);
        let after = fly.stats();
        let result = (
            fly.readout().total(),
            after.delivered - before.delivered,
            after.updates - before.updates,
            fly.state_hash(),
        );
        assert!(
            last.is_none_or(|last| last == result),
            "a repeat gave another result"
        );
        last = Some(result);
    }
    let (spikes, delivered, updates, hash) = last.expect("at least one repeat ran");
    let per_second = |count: u64| count as f64 / options.seconds;
    Measured {
        best: walls.iter().copied().fold(f64::INFINITY, f64::min),
        worst: walls.iter().copied().fold(0.0, f64::max),
        spikes: per_second(spikes),
        delivered: per_second(delivered),
        updates: per_second(updates),
        hash,
    }
}

fn grouped(value: f64) -> String {
    let digits = format!("{:.0}", value);
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn main() {
    let options = options();
    let started = Instant::now();
    let file = GraphFile::open(&options.graph).expect("the graph file opens");
    let graph = file.graph();
    let net: Arc<Network<f32>> =
        Network::new(Arc::clone(graph), Model::shiu()).expect("the model is valid");
    let neurons = graph.neuron_count();
    println!(
        "graph: {} ({}), {} neurons, {} edges, opened in {:.2} s",
        file.manifest().dataset,
        file.manifest().policy.label(),
        grouped(neurons as f64),
        grouped(graph.edge_count() as f64),
        started.elapsed().as_secs_f64()
    );
    println!("graph file id: {}", file.id());
    println!(
        "settle {} s, measure {} s of simulated time, best of {}; step {} ms; seed {SEED}; \
         32-bit state; {} cores available",
        options.settle,
        options.seconds,
        options.repeats,
        net.model().dt,
        std::thread::available_parallelism().map_or(1, usize::from)
    );

    let conditions = conditions(&file);
    let step_count = steps(net.model(), 1.0) as f64;
    println!("\n## One fly\n");
    println!(
        "| Condition | Driven neurons | Kernel | Spikes per simulated second | Edges delivered \
         per simulated second | Neurons stepped per step | Wall seconds per simulated second \
         (best, worst) | Times real time | Result hash |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    for condition in &conditions {
        let kernels: &[Kernel] = if options.dense {
            &[Kernel::Dense, Kernel::Lazy]
        } else {
            &[Kernel::Lazy]
        };
        for &kernel in kernels {
            let m = measure(&net, kernel, &condition.driven, &options);
            println!(
                "| {} | {} | {} | {} | {} | {} | {:.3}, {:.3} | {:.2} | `{:016x}` |",
                condition.name,
                grouped(condition.driven.len() as f64),
                kernel.name(),
                grouped(m.spikes),
                grouped(m.delivered),
                grouped(m.updates / step_count),
                m.best,
                m.worst,
                1.0 / m.best,
                m.hash
            );
        }
    }

    println!("\n## Many flies (lazy kernel, one thread per fly)\n");
    println!(
        "| Condition | Flies | Wall seconds per simulated second | Fly-seconds per wall second \
         | Against one fly |"
    );
    println!("|---|---|---|---|---|");
    for name in ["sugar", "visual"] {
        let condition = conditions
            .iter()
            .find(|condition| condition.name == name)
            .expect("the condition exists");
        let mut single = 0.0;
        for &count in &options.flies {
            let seeds: Vec<u64> = (0..count as u64).map(|fly| SEED + fly).collect();
            let mut flies = Population::new(Arc::clone(&net), Kernel::Lazy, &seeds);
            for fly in flies.flies_mut() {
                for &neuron in &condition.driven {
                    fly.drive(neuron, RATE).expect("the rate is valid");
                }
            }
            let settle = steps(net.model(), options.settle);
            assert!(flies.advance(settle, count).iter().all(Result::is_ok));
            let timed = steps(net.model(), options.seconds);
            let started = Instant::now();
            assert!(flies.advance(timed, count).iter().all(Result::is_ok));
            let wall = started.elapsed().as_secs_f64() / options.seconds;
            let throughput = count as f64 / wall;
            if count == options.flies[0] {
                single = throughput / count as f64;
            }
            println!(
                "| {name} | {count} | {wall:.3} | {throughput:.2} | {:.2} |",
                throughput / single
            );
        }
    }

    println!("\n## Memory\n");
    let graph_bytes = (neurons + 1) * 4 + graph.edge_count() * 6;
    let megabytes = |bytes: usize| bytes as f64 / (1024.0 * 1024.0);
    println!("| What | MiB |");
    println!("|---|---|");
    println!(
        "| Graph, shared by every fly | {:.1} |",
        megabytes(graph_bytes)
    );
    for kernel in [Kernel::Dense, Kernel::Lazy] {
        let mut fly: Fly<f32> = Fly::new(Arc::clone(&net), kernel, SEED);
        if let Some(condition) = conditions.last() {
            for &neuron in &condition.driven {
                fly.drive(neuron, RATE).expect("the rate is valid");
            }
        }
        fly.advance(steps(net.model(), 0.05))
            .expect("a short run runs");
        println!(
            "| One fly, {} kernel, after a busy run | {:.2} |",
            kernel.name(),
            megabytes(fly.memory())
        );
    }
}
