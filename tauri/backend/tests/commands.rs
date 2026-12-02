//! The backend on the real brain, through its commands.
//!
//! These need the published MaleCNS graph file in `~/.drosophila/graphs/` and
//! the repository's harness and experiments. Where the graph file is not
//! there, each test says so and passes without running: a machine without the
//! data cannot check them.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use drosophila_app_backend::session::{HEADER, MAGIC, OPEN, TICK_MS, VERSION};
use drosophila_app_backend::{Backend, Config};
use drosophila_core::bench::{Bench, Experiment, Keep, Variant};
use drosophila_core::data::GraphFile;
use drosophila_core::harness::Harness;
use drosophila_core::sim::{Act, Body, BodyKind, JointedBody, Live, Scenario, WorldRecording};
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
        scenarios: core.join("scenarios"),
        saved_scenarios: history.join("scenarios"),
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

/// The tick a snapshot was made at.
fn tick_of(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[8..16].try_into().unwrap())
}

/// One section of a snapshot, by the description's layout.
fn section(description: &Value, bytes: &[u8], name: &str) -> Vec<f32> {
    let sections = description["snapshot"]["sections"].as_array().unwrap();
    let found = sections.iter().find(|one| one["name"] == name).unwrap();
    let offset = found["offset"].as_u64().unwrap() as usize;
    let floats = (found["count"].as_u64().unwrap() * found["width"].as_u64().unwrap()) as usize;
    bytes[offset..offset + floats * 4]
        .chunks_exact(4)
        .map(|four| f32::from_le_bytes(four.try_into().unwrap()))
        .collect()
}

/// Waits until something is so, however busy the machine is: these tests run
/// side by side, each with a brain of its own.
fn until(what: &str, mut so: impl FnMut() -> bool) {
    for _ in 0..3000 {
        if so() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("it did not come about: {what}");
}

/// The kind of the last line of the live simulation's log.
fn last_logged(backend: &Backend) -> String {
    let described = ask(backend, json!({"cmd": "session"}));
    described["log"].as_array().unwrap().last().unwrap()["kind"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// Waits until the live simulation has made this many ticks and stands still.
fn at_tick(backend: &Backend, tick: u64) -> Arc<Vec<u8>> {
    for _ in 0..18000 {
        let bytes = backend.snapshot().expect("a simulation is open");
        if tick_of(&bytes) >= tick {
            return bytes;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the simulation did not reach tick {tick}");
}

#[test]
fn a_live_simulation_through_commands_is_the_one_made_without_the_app() {
    let folder = tempfile::tempdir().unwrap();
    let Some((backend, config)) = backend(folder.path()) else {
        return;
    };
    assert!(backend.snapshot().is_none());
    assert_eq!(ask(&backend, json!({"cmd": "session"})), Value::Null);
    let listed = ask(&backend, json!({"cmd": "scenarios"}));
    let escape = listed
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "escape")
        .expect("the escape scenario is listed")
        .clone();
    assert_eq!(escape["saved"], false);
    let path = escape["path"].as_str().unwrap().to_owned();

    // Opened, it stands at tick 0, described, with a first snapshot.
    let opened = ask(
        &backend,
        json!({"cmd": "open_session", "path": path, "seed": 0, "watch": [
            {"name": "giant fiber", "selector": {"type": ["DNp01"]}},
            {"name": "nothing", "selector": {"type": ["no such type"]}},
        ]}),
    );
    assert_eq!(opened["scenario"]["name"], "escape");
    assert_eq!(
        (opened["base"].clone(), opened["flies"].clone()),
        (json!([Variant::LATEST_IS]), json!(1))
    );
    assert_eq!(opened["limit"], 6.0);
    assert_eq!(
        (opened["open"].clone(), opened["record"].clone()),
        (json!(false), json!(true))
    );
    assert!(opened["log"][0]["kind"] == "refused", "{}", opened["log"]);
    let gauges = opened["gauges"].as_array().unwrap();
    let fiber = gauges
        .iter()
        .position(|one| one["name"] == "giant fiber")
        .unwrap();
    assert_eq!(gauges[fiber]["neurons"], json!([1, 1, 0]));
    assert!(
        gauges
            .iter()
            .any(|one| one["name"] == "walk_forward" && one["slot"].is_u64())
    );
    assert!(
        opened["parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one["name"] == "gait" && one["on"] == true)
    );
    assert_eq!(opened["inputs"]["walk_drive"], 0.5);
    assert_eq!(opened["names"]["eyes"][0].as_array().unwrap().len(), 880);

    let first = backend.snapshot().unwrap();
    let word = |at: usize| u32::from_le_bytes(first[at..at + 4].try_into().unwrap());
    assert_eq!((word(0), word(4), tick_of(&first)), (MAGIC, VERSION, 0));
    assert_eq!(word(48) & 1, 0, "opened, it stands still");
    assert_eq!(opened["kept"], json!([0, 0]));
    assert_eq!(opened["kept_bytes"], first.len());
    assert_eq!(opened["snapshot"]["header"], HEADER);
    let last = opened["snapshot"]["sections"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    let end = last["offset"].as_u64().unwrap()
        + 4 * last["count"].as_u64().unwrap() * last["width"].as_u64().unwrap();
    assert_eq!(first.len() as u64, end);
    assert_eq!(section(&opened, &first, "sensed").len(), 3100);

    // The same run made without the app: the same things done at the same
    // ticks.
    let file = GraphFile::open(&config.graph).unwrap();
    let harness = Harness::from_json(&std::fs::read_to_string(&config.harness).unwrap()).unwrap();
    let bench = Bench {
        file: &file,
        harness: &harness,
    };
    let opened_under = Variant {
        extends: vec![Variant::LATEST.to_owned()],
        ..Variant::default()
    }
    .resolved(&[])
    .unwrap();
    let scenario = opened_under
        .scenario(&Scenario::from_json(&std::fs::read_to_string(&path).unwrap()).unwrap())
        .unwrap();
    let fly = bench.fly(&opened_under, TICK_MS, 0).unwrap();
    let mut alone = Live::open(&scenario, vec![fly], 0, 50).unwrap();
    for _ in 0..10 {
        alone.step().unwrap();
    }

    // Ten ticks exactly, whatever the pace; then things done by hand.
    ask(&backend, json!({"cmd": "step", "ticks": 10}));
    let tenth = at_tick(&backend, 10);
    assert_eq!(tick_of(&tenth), 10);
    let state = alone.simulation().creatures()[0].body().state().clone();
    let drawn = section(&opened, &tenth, "flies");
    assert_eq!(drawn[0..3], state.position.map(|value| value as f32));
    assert_eq!(drawn[3], state.yaw as f32);
    let acted = section(&opened, &tenth, "acted");
    assert_eq!(
        acted,
        alone
            .simulation()
            .acted(0)
            .iter()
            .map(|&value| value as f32)
            .collect::<Vec<_>>()
    );

    let acts = [
        json!({"edit": {"add": {"name": "post", "form": {"cylinder": {"radius": 1.0, "height": 4.0}},
            "position": [5.0, 5.0, 0.0], "solid": true}}}),
        json!({"input": {"name": "walk_drive", "value": 0.8}}),
        json!({"part": {"name": "hover", "on": true}}),
    ];
    for act in &acts {
        ask(&backend, json!({"cmd": "act", "act": act}));
        alone
            .act(serde_json::from_value::<Act>(act.clone()).unwrap())
            .unwrap();
    }
    // One that cannot be done is refused in the log and changes nothing.
    ask(
        &backend,
        json!({"cmd": "act", "act": {"edit": {"remove": "no such thing"}}}),
    );
    ask(&backend, json!({"cmd": "step", "ticks": 40}));
    at_tick(&backend, 50);
    for _ in 0..40 {
        alone.step().unwrap();
    }
    // The description is made again a little after the tick it tells of.
    let mut described = Value::Null;
    until("the description tells of tick 50", || {
        described = ask(&backend, json!({"cmd": "session"}));
        described["kept"] == json!([0, 50])
    });
    assert!(described["structure"].as_u64() > opened["structure"].as_u64());

    // Every tick made can be looked back at, each read with the things there
    // were then: the post was put in before tick 11.
    assert_eq!(described["kept"], json!([0, 50]));
    let eras = described["eras"].as_array().unwrap();
    assert_eq!(
        eras.iter()
            .map(|era| era["from"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [0, 11]
    );
    assert_eq!(eras[1]["things"][0]["name"], "post");
    let back = backend.snapshot_at(10).unwrap();
    assert_eq!(
        (tick_of(&back), section(&opened, &back, "flies")),
        (10, drawn.clone())
    );
    assert_eq!(section(&opened, &back, "acted"), acted);
    let after = backend.snapshot_at(11).unwrap();
    assert_eq!(
        u32::from_le_bytes(after[60..64].try_into().unwrap()),
        1,
        "one thing"
    );
    assert_eq!(after.len(), back.len() + 16);
    assert!(backend.snapshot_at(51).is_none(), "not simulated yet");
    assert_eq!(
        tick_of(&backend.snapshot().unwrap()),
        50,
        "looking back moves nothing"
    );
    assert_eq!(described["things"].as_array().unwrap().len(), 1);
    assert_eq!(described["inputs"]["walk_drive"], 0.8);
    let kinds: Vec<&str> = described["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| line["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        ["refused", "act", "act", "act", "refused"],
        "{}",
        described["log"]
    );
    assert!(described["engineered"].to_string().contains("hover"));

    let saved = ask(&backend, json!({"cmd": "save_session"}));
    assert_eq!(
        (
            saved["ticks"].clone(),
            saved["acts"].clone(),
            saved["hashes"].clone()
        ),
        (json!(50), json!(2), json!(1))
    );
    let run = saved["run"].as_str().unwrap();
    let text = std::fs::read_to_string(config.history.join(run).join("recording.json")).unwrap();
    assert_eq!(WorldRecording::from_json(&text).unwrap(), alone.recording());

    // The saved recording, made again on a new brain, meets its hash.
    let checked = ask(&backend, json!({"cmd": "check_recording", "run": run}));
    assert_eq!(checked["replays"], "exact");
    let history = ask(&backend, json!({"cmd": "history"}));
    assert_eq!(
        (
            history[0][1]["kind"].clone(),
            history[0][1]["replays"].clone()
        ),
        (json!("simulation"), json!("exact"))
    );

    // Running, then paused: it stands still.
    ask(&backend, json!({"cmd": "pace", "pace": "fast"}));
    at_tick(&backend, 60);
    ask(&backend, json!({"cmd": "pace", "pace": "paused"}));
    // The tick it was in the middle of is finished; then it says it stands.
    let running = |bytes: &[u8]| u32::from_le_bytes(bytes[48..52].try_into().unwrap()) & 1 == 1;
    let mut stood = backend.snapshot().unwrap();
    for _ in 0..3000 {
        if !running(&stood) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        stood = backend.snapshot().unwrap();
    }
    assert!(!running(&stood), "it did not pause");
    std::thread::sleep(Duration::from_millis(300));
    let still = backend.snapshot().unwrap();
    assert_eq!(tick_of(&still), tick_of(&stood));
    assert!(!running(&still));

    // The world as it stands, as a scenario file of the app's own.
    let kept = ask(&backend, json!({"cmd": "save_scenario", "name": "A post"}));
    let kept_path = PathBuf::from(kept["path"].as_str().unwrap());
    assert!(kept_path.starts_with(&config.saved_scenarios));
    let world = Scenario::from_json(&std::fs::read_to_string(&kept_path).unwrap()).unwrap();
    assert_eq!(
        (
            world.name.as_str(),
            world.world.things.len(),
            world.events.len()
        ),
        ("A post", 1, 0)
    );
    assert_eq!(world.inputs["walk_drive"], 0.8);
    let again: Value = serde_json::from_str(
        &backend.handle(&json!({"cmd": "save_scenario", "name": "A post"}).to_string()),
    )
    .unwrap();
    assert!(again["error"].as_str().unwrap().contains("there already"));
    let listed = ask(&backend, json!({"cmd": "scenarios"}));
    assert!(
        listed
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one["name"] == "A post" && one["saved"] == true)
    );

    // With recording off nothing is kept; on again, it is kept from there.
    ask(&backend, json!({"cmd": "record", "on": false}));
    ask(&backend, json!({"cmd": "step", "ticks": 2}));
    let reached = tick_of(&at_tick(&backend, tick_of(&still) + 2));
    // The description is made again a little after the tick it tells of.
    until("nothing kept, and said so", || {
        let described = ask(&backend, json!({"cmd": "session"}));
        described["record"] == false
            && described["kept"] == Value::Null
            && described["kept_bytes"] == json!(0)
    });
    assert!(backend.snapshot_at(10).is_none());
    ask(&backend, json!({"cmd": "record", "on": true}));
    ask(&backend, json!({"cmd": "step", "ticks": 1}));
    at_tick(&backend, reached + 1);
    until("kept from where recording was switched on", || {
        ask(&backend, json!({"cmd": "session"}))["kept"] == json!([reached, reached + 1])
    });
    assert_eq!(tick_of(&backend.snapshot_at(reached).unwrap()), reached);

    // Set to run for a time, it stops there by itself, once.
    let seconds = (reached + 7) as f64 * TICK_MS / 1000.0;
    ask(
        &backend,
        json!({"cmd": "run_for", "run_for": {"seconds": seconds}}),
    );
    ask(&backend, json!({"cmd": "pace", "pace": "fast"}));
    at_tick(&backend, reached + 7);
    let flags = |bytes: &[u8]| u32::from_le_bytes(bytes[48..52].try_into().unwrap()) & 0b11;
    until("standing, its time up", || {
        flags(&backend.snapshot().unwrap()) == 0b10
    });
    // It stays there.
    std::thread::sleep(Duration::from_millis(300));
    let stopped = backend.snapshot().unwrap();
    assert_eq!((tick_of(&stopped), flags(&stopped)), (reached + 7, 0b10));
    until("the end is in the log", || last_logged(&backend) == "end");
    let described = ask(&backend, json!({"cmd": "session"}));
    assert!((described["limit"].as_f64().unwrap() - seconds).abs() < 1e-9);
    // A length that is none is refused in the log, and the one set stays.
    ask(
        &backend,
        json!({"cmd": "run_for", "run_for": {"seconds": -1.0}}),
    );
    until("the refusal is in the log", || {
        last_logged(&backend) == "refused"
    });
    let described = ask(&backend, json!({"cmd": "session"}));
    assert!((described["limit"].as_f64().unwrap() - seconds).abs() < 1e-9);

    // With no scenario: one fly in an empty arena, with nothing held, that
    // runs until it is paused.
    let open = ask(
        &backend,
        json!({"cmd": "open_session", "seed": 1, "record": false}),
    );
    assert_eq!(
        (
            open["open"].clone(),
            open["limit"].clone(),
            open["record"].clone()
        ),
        (json!(true), Value::Null, json!(false))
    );
    assert_eq!(
        open["things"].as_array().unwrap().len() + open["inputs"].as_object().unwrap().len(),
        0
    );
    assert_eq!(
        (open["flies"].clone(), open["kept"].clone()),
        (json!(1), Value::Null)
    );
    ask(&backend, json!({"cmd": "step", "ticks": 3}));
    at_tick(&backend, 3);
    let saved = ask(&backend, json!({"cmd": "save_session"}));
    let checked = ask(
        &backend,
        json!({"cmd": "check_recording", "run": saved["run"]}),
    );
    assert_eq!(checked["replays"], "exact");

    assert_eq!(
        ask(&backend, json!({"cmd": "close_session"}))["closed"],
        true
    );
    assert!(backend.snapshot().is_none());
    let none: Value =
        serde_json::from_str(&backend.handle(&json!({"cmd": "step"}).to_string())).unwrap();
    assert!(
        none["error"]
            .as_str()
            .unwrap()
            .contains("no simulation is open")
    );
}

#[test]
fn a_fly_with_jointed_legs_is_drawn_from_where_the_core_says_its_parts_are() {
    let folder = tempfile::tempdir().unwrap();
    let Some((backend, config)) = backend(folder.path()) else {
        return;
    };

    // The figure a fly is drawn as, and how the jointed body stands.
    let drawn = ask(&backend, json!({"cmd": "figure"}));
    let stance = JointedBody::stance();
    assert_eq!(drawn["stance"]["height"], stance.height);
    let links = drawn["stance"]["links"].as_array().unwrap();
    assert_eq!(links.len(), 66);
    assert_eq!(links[0]["name"], "LF.coxa_abduct");
    let surfaces = drawn["figure"]["parts"].as_array().unwrap();
    assert!(surfaces.len() > 49);
    for surface in surfaces {
        let link = surface["link"].as_str().unwrap();
        assert!(
            link.is_empty() || links.iter().any(|one| one["name"] == link),
            "{link}"
        );
    }

    // The reduced body has no parts. A snapshot has the picture the core
    // gives of its gait stand-in on the jointed body's: 67 places, standing.
    let plain = ask(&backend, json!({"cmd": "open_session", "seed": 0}));
    assert_eq!(
        (plain["body"].clone(), plain["bodies"].clone()),
        (json!("reduced"), json!([67]))
    );
    let standing = section(&plain, &backend.snapshot().unwrap(), "parts");
    assert_eq!(standing.len(), 67 * 7);
    assert_eq!(standing[0..4], [0.0, 0.0, stance.height as f32, 1.0]);

    // The same simulation with the jointed body: its 67 parts, standing.
    let opened = ask(
        &backend,
        json!({"cmd": "open_session", "seed": 0, "body": "jointed", "run_for": {"seconds": 2.0}}),
    );
    assert_eq!(
        (opened["body"].clone(), opened["bodies"].clone()),
        (json!("jointed"), json!([67]))
    );
    assert_eq!(opened["names"]["part_fields"].as_array().unwrap().len(), 7);
    let engineered = opened["engineered"].to_string();
    assert!(
        engineered.contains("does not carry out the walking commands"),
        "{engineered}"
    );
    let first = section(&opened, &backend.snapshot().unwrap(), "parts");
    assert_eq!(first.len(), 67 * 7);
    assert_eq!(first[0..4], [0.0, 0.0, stance.height as f32, 1.0]);
    for (index, (_, at)) in stance.links.iter().enumerate() {
        let part = &first[(index + 1) * 7..(index + 2) * 7];
        for axis in 0..3 {
            assert!(
                (f64::from(part[axis]) - at[axis] - if axis == 2 { stance.height } else { 0.0 })
                    .abs()
                    < 1e-5
            );
        }
    }

    // The same run made without the app: every part is where the core has it.
    let file = GraphFile::open(&config.graph).unwrap();
    let harness = Harness::from_json(&std::fs::read_to_string(&config.harness).unwrap()).unwrap();
    let bench = Bench {
        file: &file,
        harness: &harness,
    };
    let opened_under = Variant {
        extends: vec![Variant::LATEST.to_owned()],
        ..Variant::default()
    }
    .resolved(&[])
    .unwrap();
    let mut scenario = opened_under
        .scenario(&Scenario::from_json(OPEN).unwrap())
        .unwrap();
    scenario.body = BodyKind::Jointed;
    let fly = bench.fly(&opened_under, TICK_MS, 0).unwrap();
    let mut alone = Live::open(&scenario, vec![fly], 0, 50).unwrap();
    for _ in 0..25 {
        alone.step().unwrap();
    }
    ask(&backend, json!({"cmd": "step", "ticks": 25}));
    let later = section(&opened, &at_tick(&backend, 25), "parts");
    let mut poses = Vec::new();
    alone.simulation().creatures()[0].body().poses(&mut poses);
    let expected: Vec<f32> = poses.iter().flatten().map(|&value| value as f32).collect();
    assert_eq!(later, expected);
    // No brain drives its muscles, so it has given at its joints.
    assert!(
        later[2] < first[2] - 0.05,
        "the root has sunk from {} to {}",
        first[2],
        later[2]
    );

    // The world saved as a scenario keeps the body it was run with.
    let saved = ask(&backend, json!({"cmd": "save_scenario", "name": "limp"}));
    let text = std::fs::read_to_string(saved["path"].as_str().unwrap()).unwrap();
    assert_eq!(Scenario::from_json(&text).unwrap().body, BodyKind::Jointed);
    ask(&backend, json!({"cmd": "close_session"}));
}

/// A tick need not be the experiments' 20 ms. A simulation opened at a
/// shorter one is the run the core makes at that tick, it says its tick, and
/// what is saved of it is made again at that tick.
#[test]
fn a_simulation_at_a_shorter_tick_is_the_cores_run_at_that_tick() {
    let folder = tempfile::tempdir().unwrap();
    let Some((backend, config)) = backend(folder.path()) else {
        return;
    };
    let refused = |tick: f64| -> String {
        let request = json!({"cmd": "open_session", "seed": 0, "tick_ms": tick}).to_string();
        let reply: Value = serde_json::from_str(&backend.handle(&request)).unwrap();
        reply["error"]
            .as_str()
            .unwrap_or_else(|| panic!("a tick of {tick} ms was not refused"))
            .to_owned()
    };
    assert!(refused(0.01).contains("from 0.5 to 100 ms"));
    assert!(refused(1000.0).contains("from 0.5 to 100 ms"));
    // Not a whole number of the model's steps.
    assert!(refused(1.05).contains("1.05"));

    let plain = ask(&backend, json!({"cmd": "open_session", "seed": 3}));
    assert_eq!(plain["tick_ms"], TICK_MS);
    let opened = ask(
        &backend,
        json!({"cmd": "open_session", "seed": 3, "tick_ms": 1.0, "run_for": {"seconds": 2.0}}),
    );
    assert_eq!(opened["tick_ms"], 1.0);
    assert_eq!(opened["limit"], 2.0);

    let file = GraphFile::open(&config.graph).unwrap();
    let harness = Harness::from_json(&std::fs::read_to_string(&config.harness).unwrap()).unwrap();
    let bench = Bench {
        file: &file,
        harness: &harness,
    };
    let opened_under = Variant {
        extends: vec![Variant::LATEST.to_owned()],
        ..Variant::default()
    }
    .resolved(&[])
    .unwrap();
    let scenario = opened_under
        .scenario(&Scenario::from_json(OPEN).unwrap())
        .unwrap();
    let fly = bench.fly(&opened_under, 1.0, 3).unwrap();
    let mut alone = Live::open(&scenario, vec![fly], 3, 1000).unwrap();
    // A quarter of a second: 250 ticks, where the usual tick makes 12.
    for _ in 0..250 {
        alone.step().unwrap();
    }
    ask(&backend, json!({"cmd": "step", "ticks": 250}));
    let bytes = at_tick(&backend, 250);
    let state = alone.simulation().creatures()[0].body().state();
    let flies = section(&opened, &bytes, "flies");
    assert_eq!(
        flies[0..4],
        [
            state.position[0] as f32,
            state.position[1] as f32,
            state.position[2] as f32,
            state.yaw as f32
        ]
    );
    let mut poses = Vec::new();
    alone.simulation().creatures()[0].body().poses(&mut poses);
    let expected: Vec<f32> = poses.iter().flatten().map(|&value| value as f32).collect();
    assert_eq!(section(&opened, &bytes, "parts"), expected);

    // Saved, it says its tick, and is made again at it.
    ask(&backend, json!({"cmd": "step", "ticks": 1750}));
    at_tick(&backend, 2000);
    let saved = ask(&backend, json!({"cmd": "save_session"}));
    assert_eq!(
        (saved["ticks"].clone(), saved["hashes"].clone()),
        (json!(2000), json!(2))
    );
    let run = saved["run"].as_str().unwrap();
    let text = std::fs::read_to_string(folder.path().join(run).join("recording.json")).unwrap();
    assert_eq!(WorldRecording::from_json(&text).unwrap().tick_ms, 1.0);
    let checked = ask(&backend, json!({"cmd": "check_recording", "run": run}));
    assert_eq!(checked["replays"], "exact");
    ask(&backend, json!({"cmd": "close_session"}));
}

/// The model a simulation runs under is chosen when it is opened: presets,
/// and over them constants set by hand. It is the core's fly of that variant,
/// it says what it runs with, and what is saved of it is made again with it.
#[test]
fn a_simulation_is_opened_under_the_model_that_is_asked_for() {
    let folder = tempfile::tempdir().unwrap();
    let Some((backend, config)) = backend(folder.path()) else {
        return;
    };
    let constant = |described: &Value, name: &str| -> Value {
        described["model"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["name"] == name)
            .unwrap_or_else(|| panic!("no constant {name}"))
            .clone()
    };
    // The presets the core carries are told with the status.
    let status = ask(&backend, json!({"cmd": "status"}));
    let names: Vec<&str> = status["presets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|preset| preset["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["shiu", "settled", "lineage", "vision"]);
    // `latest` is a pointer to the most recent of them, and a simulation opened
    // under it says which preset that was.
    assert_eq!(status["latest"], "vision");
    let latest = ask(
        &backend,
        json!({"cmd": "open_session", "seed": 0, "base": ["latest"]}),
    );
    assert_eq!(latest["base"], json!(["vision"]));
    assert!(
        !latest["unheard"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "ommatidium"),
        "default vision preset feeds ommatidia into the brain"
    );

    // The published model: nothing changed.
    let published = ask(
        &backend,
        json!({"cmd": "open_session", "seed": 0, "base": ["shiu"]}),
    );
    assert_eq!(published["base"], json!(["shiu"]));
    assert_eq!(published["set"], json!({}));
    assert_eq!(published["model"].as_array().unwrap().len(), 10);
    let weight = constant(&published, "weight");
    assert_eq!(
        (
            weight["value"].clone(),
            weight["published"].clone(),
            weight["unit"].clone()
        ),
        (json!(0.275), json!(0.275), json!("mV"))
    );

    // What cannot be a model is refused, with the reason.
    let refused = |model: Value| -> String {
        let request = json!({"cmd": "open_session", "seed": 0, "model": model}).to_string();
        let reply: Value = serde_json::from_str(&backend.handle(&request)).unwrap();
        reply["error"]
            .as_str()
            .unwrap_or_else(|| panic!("{model} was not refused"))
            .to_owned()
    };
    assert!(refused(json!({"wieght": 0.3})).contains("no constant wieght"));
    assert!(
        ask(&backend, json!({"cmd": "session"})).is_null(),
        "a simulation that could not be opened leaves none open"
    );

    // With no preset named it is `latest`, the most recent one; here with one
    // constant set by hand over it.
    let opened = ask(
        &backend,
        json!({"cmd": "open_session", "seed": 2, "model": {"weight": 0.19}}),
    );
    assert_eq!(opened["base"], json!([Variant::LATEST_IS]));
    let preset_weight = Variant::preset(Variant::LATEST).unwrap().model["weight"];
    assert_eq!(opened["set"], json!({"weight": 0.19}));
    let weight = constant(&opened, "weight");
    assert_eq!(
        (
            weight["value"].clone(),
            weight["preset"].clone(),
            weight["published"].clone()
        ),
        (json!(0.19), json!(preset_weight), json!(0.275))
    );
    assert_eq!(constant(&opened, "tau_synapse")["value"], 5.0);
    let changes = opened["changes"].to_string();
    assert!(changes.contains("model: weight = 0.19"), "{changes}");

    // It is the core's fly of that variant.
    let file = GraphFile::open(&config.graph).unwrap();
    let harness = Harness::from_json(&std::fs::read_to_string(&config.harness).unwrap()).unwrap();
    let bench = Bench {
        file: &file,
        harness: &harness,
    };
    let variant = Variant {
        extends: vec![Variant::LATEST.to_owned()],
        model: [("weight".to_owned(), 0.19)].into_iter().collect(),
        ..Variant::default()
    }
    .resolved(&[])
    .unwrap();
    let scenario = variant
        .scenario(&Scenario::from_json(OPEN).unwrap())
        .unwrap();
    let fly = bench.fly(&variant, TICK_MS, 2).unwrap();
    let mut alone = Live::open(&scenario, vec![fly], 2, 50).unwrap();
    ask(
        &backend,
        json!({"cmd": "act", "act": {"input": {"name": "walk_drive", "value": 0.5}}}),
    );
    alone
        .act(
            serde_json::from_value::<Act>(json!({"input": {"name": "walk_drive", "value": 0.5}}))
                .unwrap(),
        )
        .unwrap();
    for _ in 0..50 {
        alone.step().unwrap();
    }
    ask(&backend, json!({"cmd": "step", "ticks": 50}));
    // Asking to record when already recording must be a no-op and keep tick indexing intact.
    ask(&backend, json!({"cmd": "record", "on": true}));
    let bytes = at_tick(&backend, 50);
    let state = alone.simulation().creatures()[0].body().state();
    let flies = section(&opened, &bytes, "flies");
    assert_eq!(
        flies[0..4],
        [
            state.position[0] as f32,
            state.position[1] as f32,
            state.position[2] as f32,
            state.yaw as f32
        ]
    );
    assert!(
        state.position[0].hypot(state.position[1]) > 1.0,
        "it has walked"
    );

    // Saved, it keeps what was set by hand and is made again with it.
    let saved = ask(&backend, json!({"cmd": "save_session"}));
    let run = saved["run"].as_str().unwrap();
    let meta: Value = serde_json::from_str(
        &std::fs::read_to_string(folder.path().join(run).join("meta.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(meta["model"], json!({"weight": 0.19}));
    let checked = ask(&backend, json!({"cmd": "check_recording", "run": run}));
    assert_eq!(checked["replays"], "exact");
    ask(&backend, json!({"cmd": "close_session"}));
}
