//! The experiment bench on the nine-neuron test graph: variants, experiments,
//! expectations, traces, recordings and screens.
//!
//! In that graph two taste neurons (LB3c) drive the left descending neuron
//! (DNa02) hard, which drives the motor neuron (MN9) hard. The right DNa02 is
//! inhibitory and weakly connected.

mod common;

use std::sync::Arc;

use common::{WORLD_HARNESS, harness_graph_file};
use drosophila_core::bench::{
    Bench, Experiment, Keep, Protocol, Relation, Screen, Variant, Watch, between,
};
use drosophila_core::data::{GraphFile, Selector};
use drosophila_core::harness::Harness;
use drosophila_core::kernel::Model;
use drosophila_core::sim::SimError;

const DRINK: &str = include_str!("../scenarios/drink.json");

struct Lab {
    file: GraphFile,
    harness: Harness,
    _directory: tempfile::TempDir,
}

fn lab() -> Lab {
    let directory = tempfile::tempdir().unwrap();
    Lab {
        file: harness_graph_file(directory.path()),
        harness: Harness::from_json(WORLD_HARNESS).unwrap(),
        _directory: directory,
    }
}

impl Lab {
    fn bench(&self) -> Bench<'_> {
        Bench {
            file: &self.file,
            harness: &self.harness,
        }
    }
}

fn variant(json: &str) -> Variant {
    Variant::from_json(json).unwrap()
}

/// Sugar at the proboscis from 0.2 s to 0.8 s of one second, read at the relay
/// and at the motor neuron.
const SUGAR: &str = r#"{
  "name": "sugar",
  "about": "Sugar at the proboscis drives the motor neuron through one relay.",
  "source": "a test",
  "variants": [
    {"name": "no relay", "silence": [{"type": ["DNa02"], "side": ["L"]}]},
    {"name": "muted relay", "mute": [{"type": ["DNa02"], "side": ["L"]}]},
    {"name": "weak", "edges": [{"from": {"type": ["DNa02"]}, "to": {"type": ["MN9"]}, "scale": 0.01}]},
    {"name": "reversed", "signs": [{"where": {"type": ["DNa02"], "side": ["L"]}, "sign": -1}]},
    {"name": "light", "model": {"weight": 0.001}},
    {"name": "light and weak", "extends": ["light", "weak"]},
    {"name": "held", "hold": [{"where": {"type": ["MN9"]}, "current": 15.0}]},
    {"name": "no wiring", "condition": "edges_removed"}
  ],
  "protocol": {"brain": {
    "seconds": 1.0,
    "steps": [{"from": 0.2, "until": 0.8, "sensors": {"taste_labellum.sugar": 1.0}}],
    "window": [0.3, 0.8]
  }},
  "read": {"relay": {"type": ["DNa02"], "side": ["L"]}, "motor": {"type": ["MN9"]}},
  "expect": [
    {"measure": "motor", "variant": "intact", "is": "above", "value": 20.0},
    {"measure": "motor", "variant": "no relay", "is": "lower", "by": 10.0,
     "in_fly": "nothing; this is the test graph", "source": "a test"},
    {"measure": "relay", "variant": "weak", "is": "same"},
    {"measure": "motor", "variant": "weak", "is": "higher"},
    {"measure": "act:proboscis_extend", "variant": "reversed", "is": "below", "value": 0.01}
  ],
  "seeds": 4
}"#;

#[test]
fn presets_are_variants_and_variants_fold_what_they_extend() {
    let settled = Variant::preset("settled").unwrap();
    assert_eq!(settled.model["weight"], 0.2);
    assert_eq!(settled.signs.len(), 4);
    assert!(Variant::preset("shiu").unwrap().is_plain());
    assert!(Variant::preset("nothing").is_none());
    assert_eq!(Variant::presets().len(), 4);
    // `lineage` is written by a tool from the dataset: its weight is the published one
    // carried over, and its signs name lineages.
    let lineage = Variant::preset("lineage").unwrap();
    assert!(lineage.model["weight"] < 0.275);
    assert!(lineage.edge_table.is_none());
    assert_eq!(lineage.signs.len(), 10);
    // `vision` extends `lineage` with photoreceptor-driven optics and graded/shunting optic lobes.
    let vision = Variant::preset("vision").unwrap();
    assert_eq!(vision.extends, ["lineage"]);
    assert!(vision.stand_ins.iter().any(|s| s == "phototransduction"));
    assert!(!vision.tau_membrane.is_empty());
    assert!(!vision.conductance.is_empty());
    // `latest` points to a preset the crate carries and gives it under its own name.
    assert_eq!(
        Variant::preset(Variant::LATEST).unwrap().name,
        Variant::LATEST_IS
    );
    assert_eq!(Variant::fixed("latest"), "vision");
    assert_eq!(Variant::fixed("settled"), "settled");
    assert!(
        Variant::presets()
            .iter()
            .all(|preset| preset.name != "latest")
    );
    let through = Experiment::from_json(
        r#"{"name": "x", "about": "", "source": "a test", "base": ["latest"],
            "variants": [{"name": "a", "extends": ["latest"]}],
            "protocol": {"brain": {"seconds": 0.1}}, "read": {}, "expect": []}"#,
    )
    .unwrap();
    assert_eq!(through.base, ["vision"]);
    assert_eq!(through.variants[0].extends, ["vision"]);

    // A variant that leaves one addition of a preset out says so by overriding
    // it: later rules win.
    let known = [variant(
        r#"{"name": "quiet", "silence": [{"type": ["KC"]}], "model": {"weight": 0.3}}"#,
    )];
    let child = variant(
        r#"{"name": "child", "extends": ["settled", "quiet"],
            "signs": [{"where": {"transmitter": ["histamine"]}, "sign": 1}],
            "model": {"delay": 1.0}}"#,
    );
    let resolved = child.resolved(&known).unwrap();
    assert_eq!(resolved.name, "child");
    assert_eq!(resolved.signs.len(), 5, "the preset's four, then its own");
    assert_eq!(resolved.signs[4].sign, 1);
    assert_eq!(
        (resolved.model["weight"], resolved.model["delay"]),
        (0.3, 1.0)
    );
    assert_eq!(resolved.silence.len(), 1);
    let model = resolved.model(Model::shiu()).unwrap();
    assert_eq!(
        (model.weight, model.delay, model.tau_synapse),
        (0.3, 1.0, 5.0)
    );
    assert!(
        resolved
            .changes()
            .iter()
            .any(|line| line.contains("weight = 0.3"))
    );

    // The tag is of what changes, not of the name.
    let mut renamed = resolved.clone();
    renamed.name = "other".to_owned();
    renamed.about = "the same changes".to_owned();
    assert_eq!(renamed.tag(), resolved.tag());
    assert_eq!(resolved.tag().len(), 16);
    assert_eq!(Variant::default().tag(), "");
    renamed.control_seed = 9;
    assert_ne!(renamed.tag(), resolved.tag());

    // Two variants that share a base, combined: the base is taken once, so it
    // does not undo what the first of them changed.
    let family = [
        variant(r#"{"name": "base", "model": {"weight": 0.2}, "silence": [{"type": ["KC"]}]}"#),
        variant(r#"{"name": "heavy", "extends": ["base"], "model": {"weight": 0.5}}"#),
        variant(r#"{"name": "slow", "extends": ["base"], "model": {"delay": 3.0}}"#),
    ];
    let both = variant(r#"{"name": "both", "extends": ["heavy", "slow"]}"#)
        .resolved(&family)
        .unwrap();
    assert_eq!((both.model["weight"], both.model["delay"]), (0.5, 3.0));
    assert_eq!(both.silence.len(), 1, "the base's changes are made once");

    assert!(
        variant(r#"{"extends": ["nobody"]}"#)
            .resolved(&known)
            .is_err()
    );
    let round = [variant(r#"{"name": "a", "extends": ["a"]}"#)];
    assert!(round[0].resolved(&round).is_err());
    assert!(
        variant(r#"{"model": {"wait": 1.0}}"#)
            .model(Model::shiu())
            .is_err()
    );
    assert!(
        variant(r#"{"condition": "upside_down"}"#)
            .condition()
            .is_err()
    );
    assert!(Variant::from_json(r#"{"sign": 1}"#).is_err());
}

#[test]
fn a_variant_makes_its_graph_from_the_file_without_touching_it() {
    let lab = lab();
    let base = lab.file.graph();
    // Rows: 0 and 1 are DNa02 left and right, 2 and 3 LB3c, 6 MN9.
    assert_eq!(
        (base.count(0, 6), base.count(2, 0), base.count(1, 6)),
        (300, 400, -6)
    );

    // Nothing to change: the file's own graph, shared.
    let plain = variant(r#"{"silence": [{"type": ["KC"]}]}"#);
    assert!(Arc::ptr_eq(&plain.graph(&lab.file).unwrap(), base));

    // A sign is given whatever the neuron had: the inhibitory right DNa02
    // excites, the excitatory left one inhibits.
    let flipped = variant(
        r#"{"signs": [{"where": {"type": ["DNa02"], "side": ["R"]}, "sign": 1},
                      {"where": {"type": ["DNa02"], "side": ["L"]}, "sign": -1}]}"#,
    )
    .graph(&lab.file)
    .unwrap();
    assert_eq!(
        (
            flipped.count(1, 6),
            flipped.count(0, 6),
            flipped.count(2, 0)
        ),
        (6, -300, 400)
    );
    assert_eq!(flipped.edge_count(), base.edge_count());

    // A sign of zero removes every connection the neurons make.
    let cut = variant(r#"{"signs": [{"where": {"type": ["LB3c"]}, "sign": 0}]}"#)
        .graph(&lab.file)
        .unwrap();
    assert_eq!(
        (cut.count(2, 0), cut.count(3, 0), cut.count(0, 6)),
        (0, 0, 300)
    );
    assert!(cut.edge_count() < base.edge_count());

    // Connections between two groups scaled, then removed, then reversed.
    let scaled = |scale: f64| {
        variant(&format!(
            r#"{{"edges": [{{"from": {{"type": ["DNa02"]}}, "to": {{"type": ["MN9"]}}, "scale": {scale}}}]}}"#
        ))
        .graph(&lab.file)
        .unwrap()
    };
    assert_eq!(
        (scaled(0.5).count(0, 6), scaled(0.5).count(1, 6)),
        (150, -3)
    );
    assert_eq!(
        scaled(0.5).count(2, 0),
        400,
        "other connections are left alone"
    );
    assert_eq!(scaled(0.0).count(0, 6), 0);
    assert_eq!(scaled(-1.0).count(0, 6), -300);
    assert_eq!(
        scaled(1000.0).count(0, 6),
        i16::MAX,
        "held to what an edge can store"
    );
    assert_eq!(base.count(0, 6), 300);

    // A selector that picks nothing is refused, as a misspelt name would be.
    let typo = variant(r#"{"signs": [{"where": {"type": ["DNa2"]}, "sign": 1}]}"#);
    assert!(matches!(typo.graph(&lab.file), Err(SimError::World(_))));
    let typo = variant(r#"{"name": "x", "silence": [{"type": ["MN99"]}]}"#);
    assert!(lab.bench().fly(&typo, 20.0, 0).is_err());
}

#[test]
fn a_variant_scales_connections_by_a_table_it_names_with_its_digest() {
    use drosophila_core::data::container::{hex, sha256};

    let lab = lab();
    let base = lab.file.graph();
    // Rows: 0 and 1 are DNa02 left and right, 2 and 3 LB3c, 6 MN9.
    assert_eq!(
        (base.count(0, 6), base.count(1, 6), base.count(2, 0)),
        (300, -6, 400)
    );
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("ratios.tsv");
    let text = "from\tto\tscale\nDNa02\tMN9\t0.5\nno such, type\tMN9\t7\n";
    std::fs::write(&path, text).unwrap();
    let digest = hex(&sha256(text.as_bytes()))[..16].to_owned();
    let with = |rest: &str, digest: &str| {
        variant(&format!(
            r#"{{"name": "t", "edge_table": {{"file": {:?}, "digest": "{digest}"{rest}}}}}"#,
            path.to_str().unwrap()
        ))
    };

    // A pair the table lists is scaled; every other connection is left alone.
    let scaled = with("", &digest).graph(&lab.file).unwrap();
    assert_eq!(
        (scaled.count(0, 6), scaled.count(1, 6), scaled.count(2, 0)),
        (150, -3, 400)
    );
    // What the table does not list takes `otherwise`, and `finer` keeps fractions.
    let finer = with(r#", "otherwise": 0.25, "finer": 10"#, &digest)
        .graph(&lab.file)
        .unwrap();
    assert_eq!(
        (finer.count(0, 6), finer.count(1, 6), finer.count(2, 0)),
        (1500, -30, 1000)
    );
    // It comes after the rules: the sign rule is made first.
    let after = variant(&format!(
        r#"{{"signs": [{{"where": {{"type": ["DNa02"]}}, "sign": -1}}],
            "edge_table": {{"file": {:?}, "digest": "{digest}"}}}}"#,
        path.to_str().unwrap()
    ))
    .graph(&lab.file)
    .unwrap();
    assert_eq!((after.count(0, 6), after.count(1, 6)), (-150, -3));

    // The table is part of the arm: another file under the same name is refused.
    assert!(with("", "0000000000000000").graph(&lab.file).is_err());
    assert!(with("", &digest[..8]).graph(&lab.file).is_err());
    std::fs::write(&path, "from\tto\tscale\nDNa02\tMN9\t0.4\n").unwrap();
    assert!(with("", &digest).graph(&lab.file).is_err());
    // So is a table that names nothing the file has, or a column it has not.
    let nothing = "from\tto\tscale\nA\tB\t2\n";
    std::fs::write(&path, nothing).unwrap();
    let digest = hex(&sha256(nothing.as_bytes()))[..16].to_owned();
    assert!(with("", &digest).graph(&lab.file).is_err());
    assert!(
        with(r#", "from": "no column""#, &digest)
            .graph(&lab.file)
            .is_err()
    );

    // An arm with a table is not the plain arm, and one without is written as before.
    assert!(!with("", &digest).is_plain());
    assert_ne!(with("", &digest).tag(), "");
    assert!(
        !serde_json::to_string(&Variant::default())
            .unwrap()
            .contains("edge_table")
    );
}

#[test]
fn an_experiment_runs_every_arm_and_judges_what_was_expected() {
    let lab = lab();
    let experiment = Experiment::from_json(SUGAR).unwrap();
    assert_eq!(
        Experiment::from_json(&experiment.to_json()).unwrap(),
        experiment
    );
    let report = lab
        .bench()
        .run(
            &experiment,
            Keep {
                traces: true,
                recordings: false,
            },
        )
        .unwrap();
    let names: Vec<&str> = report.arms.iter().map(|arm| arm.name.as_str()).collect();
    assert_eq!(names[..3], ["intact", "no relay", "muted relay"]);
    assert_eq!(report.arms.len(), 9);
    let mean = |arm: &str, measure: &str| report.arm(arm).unwrap().measures[measure].mean;

    // Intact: the relay and the motor neuron fire, and the proboscis goes out.
    assert!(mean("intact", "relay") > 50.0 && mean("intact", "motor") > 50.0);
    assert!(mean("intact", "act:proboscis_extend") > 0.3);
    assert!(mean("intact", "spikes") > 100.0);
    // Without the relay, or with the relay's sign reversed, the motor neuron
    // is silent though the taste neurons still fire.
    assert_eq!(mean("no relay", "motor"), 0.0);
    assert_eq!(mean("reversed", "motor"), 0.0);
    assert!(mean("reversed", "relay") > 50.0);
    // A silenced neuron does not fire. A muted one fires and is not heard.
    assert_eq!(mean("no relay", "relay"), 0.0);
    assert!(mean("muted relay", "relay") > 50.0);
    assert_eq!(mean("muted relay", "motor"), 0.0);
    // A weak connection, a light weight, and both together.
    assert!(mean("weak", "motor") < mean("intact", "motor"));
    assert!(mean("light", "relay") < mean("intact", "relay"));
    assert!(mean("light and weak", "motor") <= mean("light", "motor"));
    // A current held on the motor neuron fires it before the sugar comes.
    assert!(mean("held", "motor") > mean("intact", "motor"));
    // With no wiring the taste neurons fire alone.
    assert_eq!(
        (mean("no wiring", "relay"), mean("no wiring", "motor")),
        (0.0, 0.0)
    );
    assert!(mean("no wiring", "spikes") > 100.0);

    // Each arm says what it changes, and carries its variant resolved.
    let arm = report.arm("light and weak").unwrap();
    assert_eq!(arm.changes.len(), 2);
    assert_eq!(arm.variant.model["weight"], 0.001);
    assert!(report.arm("intact").unwrap().changes.is_empty());
    assert_eq!(arm.runs.len(), 4);

    // The expectations: the fourth is wrong on purpose.
    let met: Vec<bool> = report.outcomes.iter().map(|outcome| outcome.met).collect();
    assert_eq!(met, [true, true, true, false, true]);
    assert_eq!(report.score(), Some(0.8));
    assert_eq!(report.outcomes[1].expectation.is, Relation::Lower);
    assert!(report.outcomes[1].against > 50.0 && report.outcomes[1].found == 0.0);

    // The first seed of each arm, tick by tick: nothing before the sugar.
    let trace = report.arm("intact").unwrap().trace.as_ref().unwrap();
    assert_eq!(trace.tick_ms, 20.0);
    let motor = &trace.series["motor"];
    assert_eq!(motor.len(), 50);
    assert!(motor[..10].iter().all(|&rate| rate == 0.0) && motor[20] > 50.0);
    let proboscis = &trace.series["act:proboscis_extend"];
    assert_eq!(proboscis.len(), 50);
    assert!(proboscis[5] == 0.0 && proboscis[30] > 0.3);
    assert!(
        !trace.series.contains_key("act:jump"),
        "an action that never acts is left out"
    );

    // The report as text and as data.
    let text = report.markdown();
    assert!(text.contains("| `motor` |") && text.contains("**no relay**"));
    assert!(text.contains("| **no** |") && !text.contains("act:jump"));
    assert!(report.to_json().contains("\"experiment\":\"sugar\""));

    // The same experiment again gives the same numbers.
    let again = lab.bench().run(&experiment, Keep::default()).unwrap();
    assert_eq!(
        again.arm("weak").unwrap().runs,
        report.arm("weak").unwrap().runs
    );
    assert!(again.arm("weak").unwrap().trace.is_none());
}

#[test]
fn an_experiment_is_refused_when_it_names_what_is_not_there() {
    let lab = lab();
    let change = |from: &str, to: &str| Experiment::from_json(&SUGAR.replacen(from, to, 1));
    let run = |experiment: Result<Experiment, SimError>| {
        lab.bench().run(&experiment.unwrap(), Keep::default())
    };
    assert!(
        run(change(
            r#""relay": {"type": ["DNa02"]"#,
            r#""relay": {"type": ["DNa03"]"#
        ))
        .is_err()
    );
    assert!(run(change("taste_labellum.sugar", "taste_labellum.umami")).is_err());
    assert!(run(change(r#""measure": "relay""#, r#""measure": "delay""#)).is_err());
    assert!(
        run(change(
            r#""variant": "weak", "is": "same""#,
            r#""variant": "week", "is": "same""#
        ))
        .is_err()
    );
    assert!(run(change(r#""name": "weak""#, r#""name": "no relay""#)).is_err());
    assert!(
        change(r#""name": "weak", "#, "").is_err(),
        "a variant with no name"
    );
    assert!(change(r#""seeds": 4"#, r#""seeds": 4, "sedes": 1"#).is_err());
}

#[test]
fn an_experiment_in_a_world_reports_the_scenario_and_keeps_a_recording() {
    let lab = lab();
    // The experiment and its scenario as two files, the one naming the other.
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("drink.json"), DRINK).unwrap();
    let path = folder.path().join("experiment.json");
    std::fs::write(
        &path,
        r#"{
          "name": "drink",
          "variants": [{"name": "no relay", "silence": [{"type": ["DNa02"], "side": ["L"]}]}],
          "protocol": {"world": {"scenario_file": "drink.json"}},
          "read": {"motor": {"type": ["MN9"]}},
          "expect": [{"measure": "ingested", "variant": "no relay", "is": "lower"},
                     {"measure": "responds", "variant": "intact", "is": "above", "value": 0.5}],
          "seeds": 2
        }"#,
    )
    .unwrap();
    let experiment = Experiment::from_file(&path).unwrap();
    assert!(matches!(
        &experiment.protocol,
        Protocol::World {
            scenario: Some(_),
            ..
        }
    ));
    let report = lab
        .bench()
        .run(
            &experiment,
            Keep {
                traces: true,
                recordings: true,
            },
        )
        .unwrap();
    // The scenario's terms are measures, beside the readings.
    let intact = report.arm("intact").unwrap();
    assert!(intact.measures["ingested"].mean > 0.1 && intact.measures["motor"].mean > 5.0);
    let cut = report.arm("no relay").unwrap();
    assert_eq!(
        (cut.measures["ingested"].mean, cut.measures["motor"].mean),
        (0.0, 0.0)
    );
    assert!(report.outcomes.iter().all(|outcome| outcome.met));
    assert!(
        report
            .engineered
            .iter()
            .any(|line| line.contains("tethered"))
    );
    assert_eq!(intact.trace.as_ref().unwrap().series["motor"].len(), 500);

    // Each arm's first run can be played back on a fly of that arm, and not on
    // a fly of another.
    let bench = lab.bench();
    for arm in &report.arms {
        let recording = arm.recording.as_ref().unwrap();
        let fly = bench.fly(&arm.variant, experiment.tick_ms, 0).unwrap();
        let replayed = recording.replay(vec![fly]).unwrap();
        assert_eq!(replayed.tally(0).ingested, arm.runs[0]["ingested"]);
    }
    let other = bench.fly(&cut.variant, experiment.tick_ms, 0).unwrap();
    assert!(matches!(
        intact.recording.as_ref().unwrap().replay(vec![other]),
        Err(SimError::Diverged { .. })
    ));
    assert!(Experiment::from_file(&folder.path().join("missing.json")).is_err());
}

#[test]
fn a_screen_ranks_candidates_by_what_they_change() {
    let lab = lab();
    let graph = lab.file.graph();
    let rows = |kind: &str| {
        lab.file
            .neurons()
            .select(&Selector::new([("type", vec![kind])]))
            .unwrap()
    };
    // Between the taste neurons and the motor neuron, in two connections: the
    // left relay. The right one takes a connection from the left and gives one
    // to the motor neuron, so it is on a path of three.
    assert_eq!(between(graph, &rows("LB3c"), &rows("MN9"), 2, 1), [0]);
    assert_eq!(between(graph, &rows("LB3c"), &rows("MN9"), 3, 1), [0, 1]);
    assert_eq!(
        between(graph, &rows("LB3c"), &rows("MN9"), 3, 100),
        [0],
        "only strong connections"
    );
    assert!(
        between(graph, &rows("MN9"), &rows("LB3c"), 4, 1).is_empty(),
        "paths have a direction"
    );

    let screen = |candidates: &str, more: &str| {
        Screen::from_json(&format!(
            r#"{{"name": "what the proboscis needs", "experiment": {SUGAR},
                "measure": "motor", "candidates": {candidates}{more}}}"#
        ))
        .unwrap()
    };
    // Silencing each in turn: the relay matters, the Kenyon cell does not.
    let silenced = screen(r#"{"types": ["KC", "DNa02"]}"#, "");
    let report = silenced.run(&lab.bench()).unwrap();
    assert!(report.reference.mean > 50.0 && report.on == "intact");
    assert_eq!(report.rows[0].kind, "DNa02");
    assert_eq!(
        (report.rows[0].neurons, report.rows[0].measure.mean),
        (2, 0.0)
    );
    assert!(report.rows[0].change < -50.0);
    assert_eq!(
        (report.rows[1].kind.as_str(), report.rows[1].change),
        ("KC", 0.0)
    );
    assert!(report.markdown().contains("| `DNa02` | 2 |"));
    assert!(report.to_json().contains("\"screen\""));

    // The candidates found in the graph, not listed.
    let found = screen(
        r#"{"between": {"from": {"type": ["LB3c"]}, "to": {"type": ["MN9"]}, "hops": 3, "min_contacts": 1}}"#,
        "",
    );
    let kinds = found.kinds(&lab.file).unwrap();
    assert_eq!(kinds.len(), 1);
    assert_eq!((kinds[0].0.as_str(), kinds[0].2), ("DNa02", 2));
    assert_eq!(found.run(&lab.bench()).unwrap().rows.len(), 1);

    // Driving each candidate instead: the Kenyon cell reaches the motor neuron.
    let driven = screen(r#"{"types": ["KC"]}"#, r#", "activate": 200.0, "seeds": 3"#);
    assert_eq!(driven.seeds, 3);
    let report = driven.run(&lab.bench()).unwrap();
    assert!(report.rows[0].change > 0.0, "{:?}", report.rows[0]);
    assert!(
        screen(r#"{"types": ["KD"]}"#, "")
            .run(&lab.bench())
            .is_err()
    );
}

#[test]
fn a_screen_can_make_any_change_from_any_arm_and_group_by_any_column() {
    let lab = lab();
    let screen = |more: &str| {
        Screen::from_json(&format!(
            r#"{{"name": "screen", "experiment": {SUGAR}, "measure": "motor"{more}}}"#
        ))
        .unwrap()
    };
    // From the arm in which the relay inhibits, give each candidate its
    // excitation back in turn: only the left relay brings the motor neuron back.
    let signs = screen(
        r#", "on": "reversed", "by": "side",
            "candidates": {"where": {"type": ["DNa02"]}},
            "change": {"signs": [{"where": "$candidate", "sign": 1}]}"#,
    );
    let kinds = signs.kinds(&lab.file).unwrap();
    assert_eq!(kinds.len(), 2, "one candidate for each side");
    assert_eq!(kinds[0].1.to_json(), r#"{"side":["L"],"type":["DNa02"]}"#);
    let report = signs.run(&lab.bench()).unwrap();
    assert_eq!(
        (report.on.as_str(), report.reference.mean),
        ("reversed", 0.0)
    );
    assert_eq!(report.rows[0].kind, "L");
    assert!(report.rows[0].change > 50.0 && report.rows[1].change == 0.0);

    // Scaling each candidate's connections to the motor neuron.
    let edges = screen(
        r#", "candidates": {"types": ["DNa02", "KC"]},
            "change": {"edges": [{"from": "$candidate", "to": {"type": ["MN9"]}, "scale": 0.0}]}"#,
    );
    let report = edges.run(&lab.bench()).unwrap();
    assert_eq!(
        (report.rows[0].kind.as_str(), report.rows[0].measure.mean),
        ("DNa02", 0.0)
    );

    // Candidates on paths, kept to those a selector picks.
    let among = screen(
        r#", "candidates": {"between": {"from": {"type": ["LB3c"]}, "to": {"type": ["MN9"]},
              "hops": 3, "min_contacts": 1, "among": {"side": ["R"]}}}"#,
    );
    let kinds = among.kinds(&lab.file).unwrap();
    assert_eq!(kinds.len(), 1);
    assert_eq!((kinds[0].0.as_str(), kinds[0].2), ("DNa02", 1));

    assert!(
        screen(r#", "candidates": {"types": ["KC"]}, "activate": 5.0, "change": {}"#)
            .run(&lab.bench())
            .is_err()
    );
    assert!(
        screen(r#", "candidates": {"types": ["KC"]}, "on": "nobody""#)
            .run(&lab.bench())
            .is_err()
    );
    assert!(
        screen(r#", "candidates": {"types": ["KC"]}, "change": {"silense": []}"#)
            .run(&lab.bench())
            .is_err()
    );
}

#[test]
fn an_arm_can_change_the_harness() {
    let lab = lab();
    let experiment = Experiment::from_json(
        &SUGAR
            .replacen(
                r#"{"name": "no relay","#,
                r#"{"name": "numb", "harness": [{"remove": {"channel": "taste_labellum"}}]},
    {"name": "faint", "harness": [{"scale": {"channel": "taste_labellum", "element": "sugar", "by": 0.02}}]},
    {"name": "aimed", "harness": [{"aim": {"channel": "taste_labellum", "where": {"type": ["KC"]}}}]},
    {"name": "no proboscis", "harness": [{"remove": {"channel": "proboscis_extend"}}]},
    {"name": "second sense", "harness": [
        {"remove": {"channel": "taste_labellum"}},
        {"add_sense": {"channel": "taste_labellum", "element": "bitter",
                       "target": {"where": {"type": ["LB3c"]}}, "input": "rate", "gain": 400.0,
                       "provenance": "hand_set"}}],
     "sensors": {"taste_labellum.bitter": 1.0}},
    {"name": "no relay","#,
                1,
            )
            .replacen(r#""expect": ["#, r#""expect_not": ["#, 1)
            .replacen(r#""expect_not""#, r#""expect""#, 1),
    )
    .unwrap();
    let mut experiment = experiment;
    experiment.expect.clear();
    experiment.seeds = 2;
    let report = lab.bench().run(&experiment, Keep::default()).unwrap();
    let mean = |arm: &str, measure: &str| report.arm(arm).unwrap().measures[measure].mean;
    // With the sense removed nothing fires. With its gain cut the relay fires
    // less. Aimed at a cell that reaches the motor neuron weakly, less again.
    assert_eq!((mean("numb", "relay"), mean("numb", "spikes")), (0.0, 0.0));
    assert!(mean("faint", "relay") < mean("intact", "relay") / 2.0);
    assert!(mean("faint", "relay") > 0.0);
    assert_eq!(mean("aimed", "relay"), 0.0);
    assert!(mean("aimed", "spikes") > 100.0);
    // With the action removed the motor neuron fires and nothing reads it.
    assert!(mean("no proboscis", "motor") > 50.0);
    assert_eq!(mean("no proboscis", "act:proboscis_extend"), 0.0);
    // A sense written into the arm, on a channel the harness did not have.
    assert!(mean("second sense", "motor") > 50.0);
    let arm = report.arm("second sense").unwrap();
    assert!(
        arm.changes
            .iter()
            .any(|line| line == "harness: taste_labellum removed")
    );
    assert!(
        arm.changes
            .iter()
            .any(|line| line.contains("sense added, taste_labellum.bitter"))
    );

    // An edit that matches nothing is refused.
    let none =
        variant(r#"{"name": "x", "harness": [{"scale": {"channel": "taste_leg", "by": 2.0}}]}"#);
    assert!(lab.bench().fly(&none, 20.0, 0).is_err());
}

#[test]
fn an_arm_can_change_the_world() {
    let lab = lab();
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("drink.json"), DRINK).unwrap();
    let path = folder.path().join("experiment.json");
    std::fs::write(
        &path,
        r#"{
          "name": "worlds",
          "variants": [
            {"name": "no drop", "scenario": {"events": []}},
            {"name": "brief", "scenario": {"seconds": 2.0}},
            {"name": "a patch", "scenario": {"events": []},
             "things": [{"add": {"name": "sugar", "form": {"patch": {"radius": 3.0}},
                                 "position": [0, 0, 0], "taste": {"sugar": 1.0}}}]},
            {"name": "both", "extends": ["brief", "a patch"]}
          ],
          "protocol": {"world": {"scenario_file": "drink.json"}},
          "seeds": 1
        }"#,
    )
    .unwrap();
    let experiment = Experiment::from_file(&path).unwrap();
    let report = lab.bench().run(&experiment, Keep::default()).unwrap();
    let mean = |arm: &str, measure: &str| report.arm(arm).unwrap().measures[measure].mean;
    assert!(mean("intact", "ingested") > 0.1);
    // No drop: nothing to drink. A shorter run: less of it drunk.
    assert_eq!(mean("no drop", "ingested"), 0.0);
    assert!(mean("brief", "ingested") < mean("intact", "ingested"));
    // A patch under its feet instead: the feet are on food for the whole run,
    // and nothing in this harness carries that to the brain.
    assert!((mean("a patch", "time_on_food") - 10.0).abs() < 1e-9);
    assert_eq!(mean("a patch", "ingested"), 0.0);
    assert!(
        (mean("both", "time_on_food") - 2.0).abs() < 1e-9,
        "patches are laid one over another"
    );
    let changes = &report.arm("a patch").unwrap().changes;
    assert!(changes.iter().any(|line| line == "world: sugar put in"));
    assert!(changes.iter().any(|line| line.starts_with("scenario: ")));

    // A key the scenario does not have is refused, and so is a world for an
    // experiment that has none.
    let typo = variant(r#"{"name": "x", "scenario": {"tethered": true}}"#);
    let Protocol::World {
        scenario: Some(scenario),
        ..
    } = &experiment.protocol
    else {
        panic!("a world protocol");
    };
    assert!(typo.scenario(scenario).is_err());
    let brain = Experiment::from_json(&SUGAR.replacen(
        r#"{"name": "no relay","#,
        r#"{"name": "elsewhere", "scenario": {"seconds": 2.0}}, {"name": "no relay","#,
        1,
    ))
    .unwrap();
    assert!(lab.bench().run(&brain, Keep::default()).is_err());
}

#[test]
fn one_fly_can_be_simulated_again_as_a_film_and_a_run_can_be_watched() {
    let lab = lab();
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("drink.json"), DRINK).unwrap();
    let path = folder.path().join("experiment.json");
    std::fs::write(
        &path,
        r#"{
          "name": "drink",
          "variants": [{"name": "no relay", "silence": [{"type": ["DNa02"], "side": ["L"]}]}],
          "protocol": {"world": {"scenario_file": "drink.json"}},
          "read": {"motor": {"type": ["MN9"]}},
          "seeds": 2
        }"#,
    )
    .unwrap();
    let experiment = Experiment::from_file(&path).unwrap();
    let bench = lab.bench();

    // Watched: every fly counted, and the same report.
    let watch = Watch::default();
    let report = bench
        .run_watched(&experiment, Keep::default(), None, &watch)
        .unwrap();
    let count =
        |value: &std::sync::atomic::AtomicUsize| value.load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!((count(&watch.total), count(&watch.done)), (4, 4));
    // Asked to stop before it starts: no fly runs.
    let stopped = Watch::default();
    stopped
        .cancel
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        bench
            .run_watched(&experiment, Keep::default(), None, &stopped)
            .is_err()
    );
    assert_eq!(count(&stopped.done), 0);

    // The film of a fly is the run the report counted, tick for tick.
    for seed in 0..2 {
        let film = bench.film(&experiment, "intact", seed).unwrap();
        let run = &report.arm("intact").unwrap().runs[seed as usize];
        assert_eq!(film.measures["ingested"], run["ingested"]);
        assert_eq!(film.measures["motor"], run["motor"]);
        assert_eq!(
            (film.frames.len(), film.tick_ms, film.seconds),
            (500, 20.0, 10.0)
        );
        assert_eq!(film.trace.series["motor"].len(), 500);
        // The drop is in the world from the tick it appears to the tick it is
        // taken away, and the film says when.
        assert_eq!(film.things.len(), 1);
        assert_eq!(film.things[0].name, "drop");
        assert!(film.frames[10].things.is_empty() && film.frames[100].things.len() == 1);
        assert!(film.frames[400].things.is_empty());
        let marks: Vec<(u64, &str)> = film
            .marks
            .iter()
            .map(|mark| (mark.tick, mark.label.as_str()))
            .collect();
        assert!(
            marks.contains(&(50, "drop appears")) && marks.contains(&(300, "drop is taken away"))
        );
        assert!(marks.iter().any(|&(_, label)| label == "first intake"));
        // The body is where the tether holds it, with its proboscis out while
        // it drinks.
        assert_eq!(film.frames[0].flies.len(), 1);
        assert!(film.frames[120].flies[0].proboscis > 0.5 && !film.frames[120].flies[0].airborne);
        assert!(film.scenario.is_some() && film.changes.is_empty());
        assert!(film.engineered.iter().any(|line| line.contains("tethered")));
        assert!(film.to_json().contains("\"arm\":\"intact\""));
    }
    let cut = bench.film(&experiment, "no relay", 0).unwrap();
    assert_eq!(cut.measures["ingested"], 0.0);
    assert_eq!(cut.changes.len(), 1);
    assert!(bench.film(&experiment, "nobody", 0).is_err());
    // The reduced body has no parts, and is filmed with the picture of its
    // gait stand-in on the jointed body's: 67 places at every tick.
    assert!(
        cut.frames
            .iter()
            .all(|frame| frame.parts.len() == 1 && frame.parts[0].len() == 67)
    );

    // A fly with jointed legs is filmed with where each of its parts is: the
    // root and its 66 links at every tick. Nothing drives its muscles, so
    // its root sinks.
    std::fs::write(
        folder.path().join("limp.json"),
        r#"{"name": "limp", "about": "A fly with jointed legs, left alone.", "seconds": 0.4,
            "body": "jointed", "flies": [{"position": [0.0, 0.0, 0.0]}], "primary": "path"}"#,
    )
    .unwrap();
    let limp = folder.path().join("limp-experiment.json");
    std::fs::write(
        &limp,
        r#"{"name": "limp", "protocol": {"world": {"scenario_file": "limp.json"}},
            "read": {"motor": {"type": ["MN9"]}}, "seeds": 1}"#,
    )
    .unwrap();
    let film = bench
        .film(&Experiment::from_file(&limp).unwrap(), "intact", 0)
        .unwrap();
    assert_eq!(film.frames.len(), 20);
    assert!(
        film.frames
            .iter()
            .all(|frame| frame.parts.len() == 1 && frame.parts[0].len() == 67)
    );
    let height = |frame: usize| film.frames[frame].parts[0][0][2];
    assert!(
        height(19) < height(0) - 0.02,
        "{} then {}",
        height(0),
        height(19)
    );
    let again: drosophila_core::bench::Film = serde_json::from_str(&film.to_json()).unwrap();
    assert_eq!(again.frames[19].parts, film.frames[19].parts);

    // The brain alone has no world to film: the readings, and no frames.
    let brain = Experiment::from_json(SUGAR).unwrap();
    let film = bench.film(&brain, "weak", 1).unwrap();
    assert!(film.frames.is_empty() && film.scenario.is_none());
    assert_eq!(film.trace.series["motor"].len(), 50);
    let report = bench.run(&brain, Keep::default()).unwrap();
    assert_eq!(
        film.measures["motor"],
        report.arm("weak").unwrap().runs[1]["motor"]
    );
}

/// Two taste neurons marked graded release at rest onto the relay, which is
/// marked graded too and so is raised without firing.
const GRADED: &str = r#"{
  "name": "graded relay",
  "about": "Neurons that do not spike, on the test graph.",
  "variants": [
    {"name": "graded", "graded": [{"type": ["LB3c"]}, {"type": ["DNa02"], "side": ["L"]}]},
    {"name": "graded, raised", "extends": ["graded"],
     "hold": [{"where": {"type": ["LB3c"]}, "current": 10.0}]},
    {"name": "graded, silent at rest", "extends": ["graded"], "model": {"release_rest": 0.0}},
    {"name": "graded, silent at rest, raised", "extends": ["graded, raised"],
     "model": {"release_rest": 0.0, "release_rate": 2.0}}
  ],
  "protocol": {"brain": {"seconds": 1.0, "window": [0.6, 1.0]}},
  "read": {"relay": {"type": ["DNa02"], "side": ["L"]}},
  "read_voltage": {"taste": {"type": ["LB3c"]}, "relay": {"type": ["DNa02"], "side": ["L"]}},
  "expect": [
    {"measure": "v:relay", "variant": "graded", "is": "higher", "by": 1.0},
    {"measure": "v:relay", "variant": "graded, raised", "is": "higher", "than": "graded", "by": 0.5},
    {"measure": "v:relay", "variant": "graded, silent at rest", "is": "same", "by": 1e-9},
    {"measure": "v:taste", "variant": "graded, raised", "is": "above", "value": 9.9},
    {"measure": "relay", "variant": "graded, raised", "is": "below", "value": 0.001}
  ],
  "seeds": 2,
  "tick_ms": 20.0
}"#;

#[test]
fn a_variant_marks_neurons_graded_and_an_experiment_reads_their_voltage() {
    let lab = lab();
    let bench = lab.bench();
    let experiment = Experiment::from_json(GRADED).unwrap();
    let report = bench
        .run(
            &experiment,
            Keep {
                traces: true,
                ..Keep::default()
            },
        )
        .unwrap();
    assert!(
        report.outcomes.iter().all(|outcome| outcome.met),
        "{}",
        report.markdown()
    );
    // Nothing moves in the fly as it is: every voltage is at rest.
    let intact = report.arm("intact").unwrap();
    assert_eq!(
        (
            intact.measures["v:relay"].mean,
            intact.measures["v:taste"].mean
        ),
        (0.0, 0.0)
    );
    // The raised taste neurons sit at their current. Neither they nor the relay
    // fire, and the motor neuron after them does: every spike is its own.
    let raised = report.arm("graded, raised").unwrap();
    assert!((raised.measures["v:taste"].mean - 10.0).abs() < 1e-3);
    assert_eq!(raised.measures["relay"].mean, 0.0);
    assert!(raised.measures["spikes"].mean > 10.0);
    // With no release at rest and a fifth of the rate, raising them moves the
    // relay by a fifth of what a tenth of the release would: the constants reach
    // the fly.
    let quiet = report.arm("graded, silent at rest, raised").unwrap();
    assert!(quiet.measures["v:relay"].mean > 0.0);
    assert!(quiet.measures["v:relay"].mean < raised.measures["v:relay"].mean);
    // The trace has the voltage tick by tick.
    let trace = raised.trace.as_ref().unwrap();
    assert_eq!(trace.series["v:relay"].len(), 50);
    assert!(trace.series["v:relay"][49] > trace.series["v:relay"][0]);

    // A variant says what it marks, and one that marks nothing is written as
    // it always was, so that its tag does not change.
    let graded = &experiment.variants[0];
    assert!(
        graded
            .changes()
            .iter()
            .any(|line| line.contains("do not spike"))
    );
    assert!(!graded.is_plain());
    let plain = variant(r#"{"name": "light", "model": {"weight": 0.001}}"#);
    assert!(!serde_json::to_string(&plain).unwrap().contains("graded"));
    assert!(
        !Variant::preset("lineage")
            .unwrap()
            .changes()
            .iter()
            .any(|line| line.contains("do not spike"))
    );
    assert!(
        Variant::presets()
            .iter()
            .filter(|preset| preset.name != "vision")
            .all(|preset| preset.graded.is_empty())
    );

    // A constant neither the model nor release has is refused, and the message
    // names both lists.
    let wrong = variant(r#"{"name": "wrong", "model": {"release_speed": 1.0}}"#);
    let message = wrong.model(Model::shiu()).unwrap_err().to_string();
    assert!(message.contains("release_rate") && message.contains("tau_synapse"));
    // Constants that cannot be run are refused when the fly is made.
    let broken = Experiment::from_json(
        r#"{"name": "broken", "variants": [{"name": "broken", "graded": [{"type": ["LB3c"]}],
            "model": {"release_step": 0.0}}],
            "protocol": {"brain": {"seconds": 0.1}}, "seeds": 1}"#,
    )
    .unwrap();
    assert!(matches!(
        bench.run(&broken, Keep::default()),
        Err(SimError::Kernel(_))
    ));
}

#[test]
fn silence_beats_gain_and_overlapping_holds_restore_when_a_step_ends() {
    let lab = lab();
    let bench = lab.bench();
    // Silence + overlapping gain on the same relay must keep it silent.
    let exp = Experiment::from_json(
        r#"{
            "name": "silence and holds",
            "variants": [
                {
                    "name": "silenced with gain",
                    "silence": [{"type": ["DNa02"]}],
                    "gain": [{"where": {"type": ["DNa02"]}, "gain": 2.0}],
                    "sensors": {"taste_labellum.sugar": 1.0}
                },
                {
                    "name": "base hold plus step hold",
                    "hold": [{"where": {"type": ["MN9"]}, "current": 12.0}]
                }
            ],
            "protocol": {
                "brain": {
                    "seconds": 0.6,
                    "steps": [
                        {"from": 0.0, "until": 0.2, "hold": [{"where": {"type": ["MN9"]}, "current": 5.0}]}
                    ],
                    "window": [0.3, 0.6]
                }
            },
            "read": {
                "relay": {"type": ["DNa02"]},
                "motor": {"type": ["MN9"]}
            },
            "seeds": 2
        }"#,
    )
    .unwrap();
    let report = bench.run(&exp, Keep::default()).unwrap();
    assert_eq!(
        report.arm("silenced with gain").unwrap().measures["relay"].mean,
        0.0
    );
    assert_eq!(
        report.arm("silenced with gain").unwrap().measures["motor"].mean,
        0.0
    );
    // After the 0.0-0.2 s step ends, the variant's 12 mV hold must still drive MN9.
    assert!(report.arm("base hold plus step hold").unwrap().measures["motor"].mean > 20.0);

    // Invalid window is refused instead of silently returning zero.
    let bad_window = Experiment::from_json(
        r#"{
            "name": "bad window",
            "protocol": {"brain": {"seconds": 0.2, "window": [0.2, 0.1]}},
            "seeds": 1
        }"#,
    )
    .unwrap();
    assert!(bench.run(&bad_window, Keep::default()).is_err());

    // Action traces still pad to the full run length when read & read_voltage are empty.
    let action_only = Experiment::from_json(
        r#"{
            "name": "action trace only",
            "protocol": {
                "brain": {
                    "seconds": 0.4,
                    "steps": [{"from": 0.2, "sensors": {"taste_labellum.sugar": 1.0}}]
                }
            },
            "seeds": 1
        }"#,
    )
    .unwrap();
    let trace_report = bench
        .run(
            &action_only,
            Keep {
                traces: true,
                recordings: false,
            },
        )
        .unwrap();
    let trace = trace_report.arm("intact").unwrap().trace.as_ref().unwrap();
    let prob = &trace.series["act:proboscis_extend"];
    assert_eq!(prob.len(), 20);
    assert!(prob[..10].iter().all(|&v| v == 0.0));

    // Adaptive graded release through Variant and Bench: a held input depolarises
    // taste neurons, and the downstream relay responds transiently then adapts back.
    let adapt_exp = Experiment::from_json(
        r#"{
            "name": "adaptive graded via bench",
            "variants": [
                {
                    "name": "adapting",
                    "graded": [{"type": ["LB3c", "DNa02"]}],
                    "model": {"release_adapt": 40.0}
                }
            ],
            "protocol": {
                "brain": {
                    "seconds": 0.6,
                    "steps": [
                        {"from": 0.2, "until": 0.5, "hold": [{"where": {"type": ["LB3c"]}, "current": 20.0}]}
                    ],
                    "window": [0.22, 0.30]
                }
            },
            "read_voltage": {"taste": {"type": ["LB3c"]}, "relay": {"type": ["DNa02"]}},
            "seeds": 1
        }"#,
    )
    .unwrap();
    let adapt_report = bench
        .run(
            &adapt_exp,
            Keep {
                traces: true,
                recordings: false,
            },
        )
        .unwrap();
    let arm = adapt_report.arm("adapting").unwrap();
    let relay = &arm.trace.as_ref().unwrap().series["v:relay"];
    assert_eq!(relay.len(), 30);
    // Settled in dark before 0.2 s, peaks shortly after 0.2 s, adapts back by 0.5 s.
    let dark = f64::from(relay[9]);
    let onset = relay[11..15].iter().copied().fold(f32::MIN, f32::max) as f64;
    let late = f64::from(relay[24]);
    assert!(onset > dark + 1.0, "onset {onset} vs dark {dark}");
    assert!(late < onset - 1.0, "late {late} vs onset {onset}");

    // Timed light is refused in a world protocol.
    let timed_world = Experiment::from_json(&format!(
        r#"{{
            "name": "timed world light",
            "variants": [{{"name": "timed", "light": [{{"current": 10.0, "from": 0.2}}]}}],
            "protocol": {{"world": {{"scenario": {DRINK}}}}},
            "seeds": 1
        }}"#
    ))
    .unwrap();
    assert!(bench.run(&timed_world, Keep::default()).is_err());

    // Rectified graded neurons in Variant: `graded_rectified` is applied before `graded`,
    // so `graded` overrides `graded_rectified` for neurons matched by both.
    let rect_exp = Experiment::from_json(
        r#"{
            "name": "rectified via bench",
            "variants": [
                {
                    "name": "all rectified",
                    "graded_rectified": [{"type": ["LB3c", "DNa02"]}],
                    "model": {"release_adapt": 40.0}
                },
                {
                    "name": "taste tonic, relay rectified",
                    "graded_rectified": [{"type": ["LB3c", "DNa02"]}],
                    "graded": [{"type": ["LB3c"]}],
                    "model": {"release_adapt": 40.0}
                }
            ],
            "protocol": {
                "brain": {
                    "seconds": 0.4,
                    "window": [0.2, 0.4]
                }
            },
            "read": {"motor": {"type": ["MN9"]}},
            "read_voltage": {"relay": {"type": ["DNa02"], "side": ["L"]}},
            "seeds": 1
        }"#,
    )
    .unwrap();
    let rect_report = bench.run(&rect_exp, Keep::default()).unwrap();
    // All rectified in dark: relay stays at 0 mV, motor stays silent.
    assert_eq!(
        rect_report.arm("all rectified").unwrap().measures["v:relay"].mean,
        0.0
    );
    assert_eq!(
        rect_report.arm("all rectified").unwrap().measures["motor"].mean,
        0.0
    );
    // Taste tonic, relay rectified: tonic taste raises relay voltage in dark,
    // while rectified relay settles to its adapted baseline and releases 0 -> motor stays silent!
    let mixed = rect_report.arm("taste tonic, relay rectified").unwrap();
    assert!(mixed.measures["v:relay"].mean > 1.0);
    assert_eq!(mixed.measures["motor"].mean, 0.0);
    assert!(mixed.changes.iter().any(|line| line.contains("rectified")));
    assert!(
        Variant::presets()
            .iter()
            .filter(|preset| preset.name != "vision")
            .all(|preset| preset.graded_rectified.is_empty())
    );
}

#[test]
fn report_markdown_handles_arms_with_different_measures_and_measured_optics_replays() {
    let lab = lab();
    let bench = lab.bench();
    // Arm 1 rotates a striped drum (producing `turn_gain` and `turn_with`);
    // Arm 2 has a stationary drum (no `turn_gain`) and uses measured optics + 5.7 deg blur.
    let exp = Experiment::from_json(
        r#"{
            "name": "mixed drum arms",
            "variants": [
                {
                    "name": "still_measured",
                    "scenario": {
                        "optics": {"geometry": "measured", "acceptance_deg": 5.7},
                        "world": {"arena": {"wall": {"stripes": {"pairs": 12, "dark": 0.1, "bright": 0.9, "turn_rate": 0.0}}}}
                    }
                }
            ],
            "protocol": {
                "world": {
                    "scenario": {
                        "name": "drum",
                        "seconds": 0.2,
                        "world": {"arena": {"radius": 30.0, "wall_height": 40.0, "wall": {"stripes": {"pairs": 12, "dark": 0.1, "bright": 0.9, "turn_rate": 1.0}}}},
                        "flies": [{"position": [0.0, 0.0, 0.0], "yaw": 0.0}],
                        "tether": "fixed",
                        "primary": "turn_gain"
                    }
                }
            },
            "seeds": 1
        }"#,
    )
    .unwrap();
    let report = bench
        .run(
            &exp,
            Keep {
                traces: false,
                recordings: true,
            },
        )
        .unwrap();
    let md = report.markdown();
    assert!(md.contains("still_measured"));
    // Both arms replay bit-for-bit deterministically.
    for arm in &report.arms {
        let recording = arm.recording.as_ref().unwrap();
        let fly = bench.fly(&arm.variant, exp.tick_ms, 0).unwrap();
        recording.replay(vec![fly]).unwrap();
    }
}
