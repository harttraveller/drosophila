//! Runs scenario files on a graph file under a harness, over several seeds, and
//! prints each score term for the fly beside the things it is compared with.
//!
//! ```text
//! cargo run --release -p drosophila-core --example scenarios -- \
//!     <graph file> <harness file> [--weight MV] [--seeds N] [--bench] <scenario file>...
//! ```
//!
//! The rows of each table:
//!
//! - `fly`: the brain, intact, on seeds 0 to N-1.
//! - `fly, other seeds`: the same on seeds N to 2N-1. The difference between
//!   these two rows is the noise floor.
//! - `still`: no brain; nothing is done.
//! - `clock`: no brain; the scenario's own schedule, which knows nothing of
//!   what is sensed.
//! - `blank input`, `sides crossed`, `rewired`: the brain under a control
//!   condition (`drosophila_core::harness::Condition`).
//!
//! A seed sets the brain's random numbers and where the fly starts.
//!
//! `--bench` adds the cost of the body and the world beside the brain's, and
//! the throughput of 1, 12 and 100 flies in one world.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

use drosophila_core::data::GraphFile;
use drosophila_core::harness::{Condition, Harness};
use drosophila_core::kernel::Model;
use drosophila_core::sim::{Body, Clock, Fly, Mind, Options, Scenario};

type Terms = BTreeMap<String, f64>;
/// The mean and the standard deviation of each term.
type Summary = BTreeMap<String, (f64, f64)>;

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2);
}

/// The mean and the standard deviation over runs of each term.
fn summary(runs: &[Terms]) -> Summary {
    let mut out = BTreeMap::new();
    let Some(first) = runs.first() else {
        return out;
    };
    let count = runs.len() as f64;
    for name in first.keys() {
        let values: Vec<f64> = runs.iter().map(|run| run[name]).collect();
        let mean = values.iter().sum::<f64>() / count;
        let spread = if runs.len() > 1 {
            (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (count - 1.0)).sqrt()
        } else {
            0.0
        };
        out.insert(name.clone(), (mean, spread));
    }
    out
}

/// Runs one job per seed on as many threads as the machine has, and returns the
/// results in the order of the seeds.
fn over_seeds<T: Send>(seeds: &[u64], job: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let queue = Mutex::new(seeds.iter().copied().enumerate().collect::<Vec<_>>());
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads.min(seeds.len()) {
            scope.spawn(|| {
                loop {
                    let Some((index, seed)) = queue.lock().unwrap().pop() else {
                        break;
                    };
                    let result = job(seed);
                    done.lock().unwrap().push((index, result));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (mut weight, mut seeds, mut bench, mut trace) = (None, 12_u64, false, false);
    let mut paths = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--weight" => weight = args.next().and_then(|value| value.parse::<f64>().ok()),
            "--seeds" => {
                seeds = args
                    .next()
                    .and_then(|value| value.parse().ok())
                    .unwrap_or_else(|| fail("--seeds needs a number"));
            }
            "--bench" => bench = true,
            "--trace" => trace = true,
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    if paths.len() < 3 {
        fail(
            "usage: scenarios <graph file> <harness file> [--weight MV] [--seeds N] [--bench] <scenario file>...",
        );
    }
    let file = GraphFile::open(&paths[0]).unwrap_or_else(|error| fail(&error.to_string()));
    let harness = std::fs::read_to_string(&paths[1])
        .map_err(|error| error.to_string())
        .and_then(|json| Harness::from_json(&json).map_err(|error| error.to_string()))
        .unwrap_or_else(|error| fail(&error));
    let mut model = Model::shiu();
    if let Some(weight) = weight {
        model.weight = weight;
    }
    println!(
        "graph {}, harness {} ({}), weight {} mV, {} seeds",
        file.id(),
        harness.name,
        harness.id(),
        model.weight,
        seeds
    );

    // One fly per condition, made once and copied for each seed.
    let make = |condition: Condition| {
        let options = Options {
            model,
            condition,
            ..Options::default()
        };
        Fly::<f32>::new(&file, &harness, options).unwrap_or_else(|error| fail(&error.to_string()))
    };
    let started = Instant::now();
    let conditions = [
        ("blank input", Condition::BlankInput),
        ("sides crossed", Condition::SidesCrossed),
        ("rewired", Condition::Rewired),
    ];
    let intact = make(Condition::Intact);
    let controls: Vec<(&str, Fly<f32>)> = conditions
        .iter()
        .map(|&(name, condition)| (name, make(condition)))
        .collect();
    let tick_ms = Mind::tick_ms(&intact);
    println!("flies made in {:.1} s", started.elapsed().as_secs_f64());

    let first: Vec<u64> = (0..seeds).collect();
    let second: Vec<u64> = (seeds..2 * seeds).collect();
    for path in &paths[2..] {
        let scenario = std::fs::read_to_string(path)
            .map_err(|error| error.to_string())
            .and_then(|json| Scenario::from_json(&json).map_err(|error| error.to_string()))
            .unwrap_or_else(|error| fail(&error));
        let started = Instant::now();
        let brain = |template: &Fly<f32>, seeds: &[u64]| -> (Vec<Terms>, Vec<String>) {
            let runs = over_seeds(seeds, |seed| {
                let mut fly = template.clone();
                fly.reset(Some(seed)).expect("a seed can be set");
                let (_, outcome) = scenario
                    .play(vec![fly], seed, 0)
                    .unwrap_or_else(|error| fail(&error.to_string()));
                (outcome.terms, outcome.engineered)
            });
            let engineered = runs.first().map(|run| run.1.clone()).unwrap_or_default();
            (runs.into_iter().map(|run| run.0).collect(), engineered)
        };
        let scripted = |clock: &Clock| -> Vec<Terms> {
            over_seeds(&first, |seed| {
                let (_, outcome) = scenario
                    .play(vec![clock.clone()], seed, 0)
                    .unwrap_or_else(|error| fail(&error.to_string()));
                outcome.terms
            })
        };

        let (fly, engineered) = brain(&intact, &first);
        let mut rows: Vec<(String, Vec<Terms>)> = vec![
            ("fly".to_owned(), fly),
            ("fly, other seeds".to_owned(), brain(&intact, &second).0),
            ("still".to_owned(), scripted(&Clock::still(tick_ms))),
            (
                "clock".to_owned(),
                scripted(
                    &scenario
                        .clock(tick_ms)
                        .unwrap_or_else(|error| fail(&error.to_string())),
                ),
            ),
        ];
        for (name, template) in &controls {
            rows.push(((*name).to_owned(), brain(template, &first).0));
        }

        println!("\n## {} ({} s)\n", scenario.name, scenario.seconds);
        println!("{}\n", scenario.about);
        println!("Not the fly's own:");
        for line in &engineered {
            println!("- {line}");
        }
        let summaries: Vec<(String, Summary)> = rows
            .iter()
            .map(|(name, runs)| (name.clone(), summary(runs)))
            .collect();
        let names: Vec<String> = summaries[0].1.keys().cloned().collect();
        println!(
            "\nPrimary term: `{}`. Mean and standard deviation over seeds.\n",
            scenario.primary
        );
        print!("| Term |");
        for (name, _) in &summaries {
            print!(" {name} |");
        }
        println!();
        println!("|---|{}", "---|".repeat(summaries.len()));
        for name in &names {
            print!("| `{name}` |");
            for (_, summary) in &summaries {
                let (mean, spread) = summary[name];
                print!(" {mean:.3} ± {spread:.3} |");
            }
            println!();
        }
        // The primary term for every seed, so that single runs can be seen.
        println!("\n`{}` by seed, fly: {}", scenario.primary, {
            let values: Vec<String> = rows[0]
                .1
                .iter()
                .map(|run| format!("{:.3}", run[&scenario.primary]))
                .collect();
            values.join(" ")
        });
        println!(
            "({:.1} s of wall time for {} runs)",
            started.elapsed().as_secs_f64(),
            rows.iter().map(|(_, runs)| runs.len()).sum::<usize>()
        );

        if trace {
            for seed in 0..2 {
                follow(&scenario, &intact, seed);
            }
        }
        if bench {
            benchmark(&scenario, &intact, tick_ms);
        }
    }
}

/// Prints what the fly did through one run, twice a second.
fn follow(scenario: &Scenario, intact: &Fly<f32>, seed: u64) {
    let mut fly = intact.clone();
    fly.reset(Some(seed)).expect("a seed can be set");
    let layout = Mind::layout(&fly).clone();
    let slot = |channel: &str| {
        layout
            .slot(channel, "")
            .expect("the channel is in the list")
    };
    let (forward, turn, halt, proboscis) = (
        slot("walk_forward"),
        slot("walk_turn"),
        slot("walk_halt"),
        slot("proboscis_extend"),
    );
    println!("\nTrace, seed {seed}:\n");
    println!(
        "| s | x, mm | y, mm | heading, rad | forward | turn | halt | proboscis | leaps so far |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    let every = (500.0 / Mind::tick_ms(&fly)).round() as u64;
    // The commands are means over the half second.
    let mut sums = [0.0; 4];
    scenario
        .play_and_watch(vec![fly], seed, 0, |simulation| {
            let acted = simulation.acted(0);
            for (sum, index) in sums.iter_mut().zip([forward, turn, halt, proboscis]) {
                *sum += acted[index] / every as f64;
            }
            if simulation.ticks() % every == 0 {
                let state = simulation.creatures()[0].body().state();
                println!(
                    "| {:.1} | {:.1} | {:.1} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {} |",
                    simulation.time(),
                    state.position[0],
                    state.position[1],
                    state.yaw,
                    sums[0],
                    sums[1],
                    sums[2],
                    sums[3],
                    simulation.tally(0).leaps.len()
                );
                sums = [0.0; 4];
            }
        })
        .unwrap_or_else(|error| fail(&error.to_string()));
}

/// The cost of the body and the world beside the brain's, and the throughput of
/// several flies in one world.
fn benchmark(scenario: &Scenario, intact: &Fly<f32>, tick_ms: f64) {
    println!("\nBenchmark on `{}`:\n", scenario.name);
    // Without a brain: what the body, the world and the eyes cost.
    let started = Instant::now();
    let repeats = 5;
    for seed in 0..repeats {
        scenario
            .play(vec![Clock::still(tick_ms)], seed, 0)
            .unwrap_or_else(|error| fail(&error.to_string()));
    }
    let bare = started.elapsed().as_secs_f64() / (repeats as f64 * scenario.seconds);
    let started = Instant::now();
    scenario
        .play(vec![intact.clone()], 0, 0)
        .unwrap_or_else(|error| fail(&error.to_string()));
    let whole = started.elapsed().as_secs_f64() / scenario.seconds;
    println!("| | Wall seconds per fly-second |");
    println!("|---|---|");
    println!("| Body, world and eyes, no brain | {bare:.5} |");
    println!("| With the brain | {whole:.5} |");
    println!(
        "| Body and world as a share of the brain's cost | {:.2}% |",
        100.0 * bare / (whole - bare).max(1e-12)
    );

    println!("\n| Flies in one world | Fly-seconds per wall second |");
    println!("|---|---|");
    for count in [1_usize, 12, 100] {
        let mut many = scenario.clone();
        many.seconds = many.seconds.min(2.0);
        many.flies = (0..count)
            .map(|index| {
                let mut start = scenario.flies[0];
                // A ring round the first fly's place, 4 mm apart.
                let angle = index as f64 * 0.7;
                let reach = 4.0 * (index as f64).sqrt();
                start.position[0] += reach * angle.cos();
                start.position[1] += reach * angle.sin();
                start
            })
            .collect();
        let minds: Vec<Fly<f32>> = (0..count as u64)
            .map(|seed| {
                let mut fly = intact.clone();
                fly.reset(Some(seed)).expect("a seed can be set");
                fly
            })
            .collect();
        let started = Instant::now();
        many.play(minds, 0, 0)
            .unwrap_or_else(|error| fail(&error.to_string()));
        println!(
            "| {count} | {:.2} |",
            count as f64 * many.seconds / started.elapsed().as_secs_f64()
        );
    }
}
