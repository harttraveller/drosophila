//! The experiment bench from the command line.
//!
//! ```text
//! flybench run    [options] <experiment file>...
//! flybench screen [options] <screen file>...
//! flybench preset [options] <preset name> --against <graph file>
//! ```
//!
//! Options:
//!
//! - `--graph <file>`: the graph file. Default: `$DROSOPHILA_GRAPH`, or the
//!   MaleCNS graph under the published signs in `~/.drosophila/graphs/`.
//!   Presets and variants are changes to this graph, so it should be the one
//!   with every connection in it.
//! - `--harness <file>`: the harness. Default: `$DROSOPHILA_HARNESS`, or the
//!   literature harness in this repository, from its root.
//! - `--seeds <n>`: run this many seeds, whatever the file says.
//! - `--out <folder>`: also write each report there as JSON.
//! - `--traces`: keep the first run of each arm tick by tick (in the JSON).
//! - `--recordings`: keep the first run of each arm in a world, to play back.
//!
//! `run` prints each report as Markdown and ends with the share of
//! expectations met. `preset` checks that a preset, made from the graph in
//! memory, is the graph in a file that was built with that preset.

use std::path::{Path, PathBuf};
use std::time::Instant;

use drosophila_core::bench::{Bench, Experiment, Keep, Screen, Variant};
use drosophila_core::data::GraphFile;
use drosophila_core::harness::Harness;

const GRAPH: &str = "~/.drosophila/graphs/malecns-v1.0.superclass-shiu-min1.graph";
const HARNESS: &str = "python/drosophila/harnesses/literature-malecns-v1.0.json";

fn fail(message: &str) -> ! {
    eprintln!("flybench: {message}");
    std::process::exit(2);
}

/// A path with a leading `~` taken to the home folder.
fn path(text: &str) -> PathBuf {
    match (text.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest),
        _ => PathBuf::from(text),
    }
}

fn stem(file: &Path) -> String {
    file.file_stem().map_or_else(
        || "report".to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    )
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        fail("usage: flybench run|screen|preset [options] <file>...");
    };
    let mut graph = std::env::var("DROSOPHILA_GRAPH").unwrap_or_else(|_| GRAPH.to_owned());
    let mut harness = std::env::var("DROSOPHILA_HARNESS").unwrap_or_else(|_| HARNESS.to_owned());
    let (mut seeds, mut out, mut against) = (None, None, None);
    let mut keep = Keep::default();
    let mut files = Vec::new();
    while let Some(arg) = args.next() {
        let mut value = |what: &str| {
            args.next()
                .unwrap_or_else(|| fail(&format!("{arg} needs {what}")))
        };
        match arg.as_str() {
            "--graph" => graph = value("a graph file"),
            "--harness" => harness = value("a harness file"),
            "--seeds" => {
                seeds = Some(
                    value("a number")
                        .parse::<u64>()
                        .unwrap_or_else(|_| fail("--seeds needs a number")),
                );
            }
            "--out" => out = Some(path(&value("a folder"))),
            "--against" => against = Some(path(&value("a graph file"))),
            "--traces" => keep.traces = true,
            "--recordings" => keep.recordings = true,
            _ => files.push(arg),
        }
    }
    if files.is_empty() {
        fail("nothing to run");
    }
    let started = Instant::now();
    let file = GraphFile::open(&path(&graph)).unwrap_or_else(|error| fail(&error.to_string()));
    let write = |name: &str, json: String| {
        if let Some(folder) = &out {
            std::fs::create_dir_all(folder)
                .and_then(|()| std::fs::write(folder.join(format!("{name}.json")), json))
                .unwrap_or_else(|error| fail(&format!("{}: {error}", folder.display())));
        }
    };

    if command == "preset" {
        let Some(built) = against else {
            fail("preset needs --against <graph file>");
        };
        let built = GraphFile::open(&built).unwrap_or_else(|error| fail(&error.to_string()));
        for name in &files {
            let preset =
                Variant::preset(name).unwrap_or_else(|| fail(&format!("no preset called {name}")));
            let made = preset
                .graph(&file)
                .unwrap_or_else(|error| fail(&error.to_string()));
            let same = *made == **built.graph();
            println!(
                "{name}: made from {} in memory, {} edges and {} contacts; the file {} has {} and {}: {}",
                &file.id()[..16],
                made.edge_count(),
                made.contact_count(),
                &built.id()[..16],
                built.graph().edge_count(),
                built.graph().contact_count(),
                if same {
                    "the same graph"
                } else {
                    "NOT the same graph"
                }
            );
            if !same {
                std::process::exit(1);
            }
        }
        println!("({:.1} s)", started.elapsed().as_secs_f64());
        return;
    }

    let harness = std::fs::read_to_string(path(&harness))
        .map_err(|error| format!("{harness}: {error}"))
        .and_then(|json| Harness::from_json(&json).map_err(|error| error.to_string()))
        .unwrap_or_else(|error| fail(&error));
    let bench = Bench {
        file: &file,
        harness: &harness,
    };
    match command.as_str() {
        "run" => {
            let (mut met, mut expected) = (0, 0);
            for name in &files {
                let mut experiment = Experiment::from_file(&path(name))
                    .unwrap_or_else(|error| fail(&error.to_string()));
                if let Some(seeds) = seeds {
                    experiment.seeds = seeds;
                }
                let began = Instant::now();
                let report = bench
                    .run(&experiment, keep)
                    .unwrap_or_else(|error| fail(&format!("{name}: {error}")));
                println!("{}", report.markdown());
                println!("({:.1} s)\n", began.elapsed().as_secs_f64());
                met += report.outcomes.iter().filter(|outcome| outcome.met).count();
                expected += report.outcomes.len();
                write(&stem(Path::new(name)), report.to_json());
            }
            if expected > 0 {
                println!("Expectations met: {met} of {expected}.");
            }
        }
        "screen" => {
            for name in &files {
                let mut screen =
                    Screen::from_file(&path(name)).unwrap_or_else(|error| fail(&error.to_string()));
                if let Some(seeds) = seeds {
                    screen.seeds = seeds;
                }
                let began = Instant::now();
                let report = screen
                    .run(&bench)
                    .unwrap_or_else(|error| fail(&format!("{name}: {error}")));
                println!("{}", report.markdown());
                println!("({:.1} s)\n", began.elapsed().as_secs_f64());
                write(&stem(Path::new(name)), report.to_json());
            }
        }
        _ => fail("the commands are run, screen and preset"),
    }
}
