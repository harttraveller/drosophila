//! Builds graph files without Python, timing each step. Useful for profiling.
//!
//!     cargo run --release --example build_graph -- <source dir> <output dir> [sign policy]
//!
//! The source directory is where `drosophila data download` puts the files
//! (`~/.drosophila`). A dataset whose files are missing is skipped.

use std::path::{Path, PathBuf};
use std::time::Instant;

use drosophila_core::data::{
    DataError, FlyWireSources, GraphFile, GraphPolicy, MaleCnsSources, Manifest, SignPolicy,
    build_flywire, build_malecns,
};

fn report(name: &str, output: &Path, build: impl FnOnce() -> Result<Manifest, DataError>) {
    let started = Instant::now();
    let manifest = match build() {
        Ok(manifest) => manifest,
        Err(error) => {
            println!("{name}: skipped or failed: {error}");
            return;
        }
    };
    let built = started.elapsed();
    let started = Instant::now();
    let file = GraphFile::open(output).expect("a file just built can be opened");
    println!(
        "{name}: {} neurons, {} edges, {} contacts, {} units; built in {:.2} s, opened in {:.2} s",
        manifest.neurons.kept,
        manifest.edges.kept.edges,
        manifest.edges.kept.contacts,
        file.units().len(),
        built.as_secs_f64(),
        started.elapsed().as_secs_f64(),
    );
    println!("  id {}", file.id());
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let (Some(sources), Some(output)) = (arguments.next(), arguments.next()) else {
        eprintln!("usage: build_graph <source dir> <output dir> [sign policy]");
        std::process::exit(2);
    };
    let (sources, output) = (PathBuf::from(sources), PathBuf::from(output));
    let sign = arguments.next().unwrap_or_else(|| "shiu".to_owned());
    let sign = SignPolicy::named(&sign).unwrap_or_else(|| {
        eprintln!(
            "unknown sign policy '{sign}'; known: {:?}",
            SignPolicy::NAMES
        );
        std::process::exit(2);
    });

    let policy = GraphPolicy::malecns(sign);
    let path = output.join(format!("malecns-v1.0.{}.graph", policy.label()));
    report("malecns-v1.0", &path, || {
        let files = MaleCnsSources {
            weights: sources.join("connectome-weights-male-cns-v1.0-minconf-0.5.feather"),
            annotations: sources.join("body-annotations-male-cns-v1.0-minconf-0.5.feather"),
            transmitters: sources.join("body-neurotransmitters-male-cns-v1.0.feather"),
        };
        build_malecns("malecns-v1.0", &files, &policy, &path)
    });

    let policy = GraphPolicy::flywire();
    for (dataset, neurons, connectivity) in [
        (
            "flywire-v783",
            "Completeness_783.csv",
            "Connectivity_783.parquet",
        ),
        (
            "flywire-v630",
            "2023_03_23_completeness_630_final.csv",
            "2023_03_23_connectivity_630_final.parquet",
        ),
    ] {
        let path = output.join(format!("{dataset}.{}.graph", policy.label()));
        report(dataset, &path, || {
            let files = FlyWireSources {
                neurons: sources.join(neurons),
                connectivity: sources.join(connectivity),
            };
            build_flywire(dataset, &files, &policy, &path)
        });
    }
}
