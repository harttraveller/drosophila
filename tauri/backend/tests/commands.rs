//! The backend on the real brain, through its commands.
//!
//! These need the published MaleCNS graph file in `~/.drosophila/graphs/` and
//! the repository's harness and experiments. Where the graph file is not
//! there, each test says so and passes without running: a machine without the
//! data cannot check them.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use drosophila_app_backend::{Backend, Config};
use drosophila_core::bench::{Bench, Experiment, Keep};
use drosophila_core::data::GraphFile;
use drosophila_core::harness::Harness;
use serde_json::{Value, json};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .find(|folder| folder.join("crates/drosophila-core/experiments").is_dir())
        .expect("the tests run inside the repository")
        .to_path_buf()
}

/// A backend on the real graph with a history folder of its own, or nothing if
/// the graph file is not on this machine.
fn backend(history: &Path) -> Option<(Arc<Backend>, Config)> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let repository = repository();
    let core = repository.join("crates/drosophila-core");
    let config = Config {
        graph: home.join(".drosophila/graphs/malecns-v1.0.superclass-shiu-min1.graph"),
        harness: repository.join("python/drosophila/harnesses/literature-malecns-v1.0.json"),
        experiments: core.join("experiments"),
        screens: core.join("screens"),
        history: history.to_path_buf(),
    };
    if !config.graph.is_file() {
        eprintln!("skipped: {} is not on this machine", config.graph.display());
        return None;
    }
    Some((
        Backend::open(config.clone()).expect("the backend opens"),
        config,
    ))
}

/// Sends a command and returns what came back under `ok`.
fn ask(backend: &Backend, command: Value) -> Value {
    let reply: Value = serde_json::from_str(&backend.handle(&command.to_string())).unwrap();
    assert!(reply.get("error").is_none(), "{command}: {reply}");
    reply["ok"].clone()
}

/// Waits for a job to end and returns how it stands.
fn wait(backend: &Backend, job: u64) -> Value {
    for _ in 0..3000 {
        let jobs = ask(backend, json!({"cmd": "jobs"}));
        let found = jobs
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["id"] == job)
            .unwrap()
            .clone();
        if found["standing"] != "running" && found["standing"] != "waiting" {
            return found;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("job {job} did not end");
}

#[test]
fn the_library_a_run_and_its_history_through_commands() {
    let history = tempfile::tempdir().unwrap();
    let Some((backend, config)) = backend(history.path()) else {
        return;
    };
    let status = ask(&backend, json!({"cmd": "status"}));
    assert_eq!(status["dataset"], "malecns-v1.0");
    assert_eq!(status["neurons"], 166_700);
    assert!(
        status["presets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|preset| preset["name"] == "settled")
    );

    // The library lists every experiment file, none of them run yet.
    let library = ask(&backend, json!({"cmd": "library"}));
    let experiments = library["experiments"].as_array().unwrap();
    assert!(experiments.len() >= 5);
    assert!(
        experiments
            .iter()
            .all(|entry| entry["error"].is_null() && entry["last"].is_null())
    );
    assert!(!library["screens"].as_array().unwrap().is_empty());
    let path = config.experiments.join("sugar-at-the-proboscis.json");
    let entry = experiments
        .iter()
        .find(|entry| entry["path"] == json!(path))
        .unwrap();
    assert_eq!(
        (entry["protocol"]["kind"].as_str(), entry["arms"].as_u64()),
        (Some("brain"), Some(5))
    );

    // One experiment: its arms with what each changes, and no report yet.
    let detail = ask(&backend, json!({"cmd": "experiment", "path": path}));
    assert_eq!(detail["arms"].as_array().unwrap().len(), 5);
    assert_eq!(detail["arms"][0]["name"], "intact");
    assert!(detail["arms"][0]["changes"].as_array().unwrap().is_empty());
    assert!(detail["report"].is_null());
    assert!(
        detail["base_changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|line| line == "model: weight = 0.2")
    );

    // Run it with two seeds, and wait.
    let job = ask(&backend, json!({"cmd": "run", "path": path, "seeds": 2}))["job"]
        .as_u64()
        .unwrap();
    let ended = wait(&backend, job);
    assert_eq!(ended["standing"], "done", "{ended}");
    assert_eq!(
        (ended["done"].as_u64(), ended["total"].as_u64()),
        (Some(10), Some(10))
    );
    let run = ended["run"].as_str().unwrap().to_owned();

    // The run is in the history, on disk, and is the experiment's last run.
    let listed = ask(&backend, json!({"cmd": "history"}));
    assert_eq!(listed[0][0], json!(run));
    assert_eq!(listed[0][1]["flies"], 10);
    assert!(history.path().join(&run).join("report.json").is_file());
    let detail = ask(&backend, json!({"cmd": "experiment", "path": path}));
    assert_eq!(detail["last"]["run"], json!(run));
    let report = ask(&backend, json!({"cmd": "report", "run": run}));
    assert_eq!(report, detail["report"]);

    // What the app's command path gave is what the bench gives without it.
    let file = GraphFile::open(&config.graph).unwrap();
    let harness = Harness::from_json(&std::fs::read_to_string(&config.harness).unwrap()).unwrap();
    let mut experiment = Experiment::from_file(&path).unwrap();
    experiment.seeds = 2;
    let direct = Bench {
        file: &file,
        harness: &harness,
    }
    .run(&experiment, Keep::default())
    .unwrap();
    let direct: Value = serde_json::from_str(&direct.to_json()).unwrap();
    assert_eq!(
        report, direct,
        "a run through the app equals the same run without it"
    );

    // One fly simulated again is the fly the report counted.
    let film = ask(
        &backend,
        json!({"cmd": "film", "path": path, "arm": "sugar", "seed": 1}),
    );
    let counted = &report["arms"]
        .as_array()
        .unwrap()
        .iter()
        .find(|arm| arm["name"] == "sugar")
        .unwrap()["runs"][1];
    assert_eq!(film["measures"]["MN9"], counted["MN9"]);
    assert!(
        film["frames"].as_array().unwrap().is_empty(),
        "the brain alone has no world"
    );
    assert_eq!(film["trace"]["series"]["MN9"].as_array().unwrap().len(), 75);
}

#[test]
fn what_cannot_be_done_is_refused_with_a_reason() {
    let history = tempfile::tempdir().unwrap();
    let Some((backend, config)) = backend(history.path()) else {
        return;
    };
    let refused = |request: &str| -> String {
        let reply: Value = serde_json::from_str(&backend.handle(request)).unwrap();
        reply["error"]
            .as_str()
            .unwrap_or_else(|| panic!("{request} was not refused"))
            .to_owned()
    };
    assert!(refused("not json").contains("not a command"));
    assert!(refused(r#"{"cmd":"fly_to_the_moon"}"#).contains("unknown variant"));
    assert!(
        refused(r#"{"cmd":"run","path":"/nowhere/at/all.json"}"#).contains("/nowhere/at/all.json")
    );
    assert!(refused(r#"{"cmd":"cancel","job":99}"#).contains("no job 99"));
    // A run is named by its folder; a path out of the history is not a name.
    assert!(
        refused(r#"{"cmd":"report","run":"../../etc/passwd"}"#).contains("not the name of a run")
    );
    assert!(refused(r#"{"cmd":"report","run":"1-nothing"}"#).contains("1-nothing"));
    let path = config.experiments.join("sugar-at-the-proboscis.json");
    assert!(
        refused(&json!({"cmd": "film", "path": path, "arm": "nobody", "seed": 0}).to_string())
            .contains("no variant called nobody")
    );

    // A job cancelled while it waits behind another never runs.
    let first = serde_json::from_str::<Value>(
        &backend.handle(&json!({"cmd": "run", "path": path, "seeds": 1}).to_string()),
    )
    .unwrap()["ok"]["job"]
        .as_u64()
        .unwrap();
    let second = serde_json::from_str::<Value>(
        &backend.handle(&json!({"cmd": "run", "path": path, "seeds": 1}).to_string()),
    )
    .unwrap()["ok"]["job"]
        .as_u64()
        .unwrap();
    backend.handle(&json!({"cmd": "cancel", "job": second}).to_string());
    assert_eq!(wait(&backend, first)["standing"], "done");
    assert_eq!(wait(&backend, second)["standing"], "cancelled");
}
