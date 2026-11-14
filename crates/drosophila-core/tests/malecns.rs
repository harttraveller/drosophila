//! Builds graph files from a small MaleCNS-shaped source set and checks every number
//! against values worked out by hand in `common::bodies` and `common::weights`.

mod common;

use std::path::Path;

use arrow_array::{Array, Float64Array, Int8Array, Int64Array, UInt32Array};
use arrow_schema::DataType;
use drosophila_core::data::{
    DataError, Effect, GraphFile, GraphPolicy, Manifest, NeuronRule, RoleAccount, Selector,
    SignPolicy, Table, Tally, build_malecns,
};

fn default_policy() -> GraphPolicy {
    GraphPolicy::malecns(SignPolicy::shiu())
}

fn build(directory: &Path, policy: &GraphPolicy) -> (Manifest, GraphFile) {
    let sources = common::standard_malecns(directory);
    let output = directory.join("out.graph");
    let manifest = build_malecns("test-v1", &sources, policy, &output).unwrap();
    let file = GraphFile::open(&output).unwrap();
    assert_eq!(file.manifest(), &manifest);
    (manifest, file)
}

fn strings(table: &Table, name: &str) -> Vec<Option<String>> {
    table
        .strings(name)
        .unwrap()
        .iter()
        .map(|value| value.map(str::to_owned))
        .collect()
}

fn some(values: &[&str]) -> Vec<Option<String>> {
    values
        .iter()
        .map(|value| Some((*value).to_owned()))
        .collect()
}

fn tally(edges: u64, contacts: u64) -> Tally {
    Tally { edges, contacts }
}

fn removed(manifest: &Manifest) -> Vec<(&str, u64, u64)> {
    manifest
        .edges
        .removed
        .iter()
        .map(|entry| (entry.rule.as_str(), entry.tally.edges, entry.tally.contacts))
        .collect()
}

fn effects(manifest: &Manifest) -> Vec<&str> {
    manifest
        .sign_groups
        .iter()
        .map(|group| group.effect.as_str())
        .collect()
}

fn groups(manifest: &Manifest) -> Vec<(&str, i8, u64, u64, u64)> {
    manifest
        .sign_groups
        .iter()
        .map(|group| {
            (
                group.label.as_str(),
                group.sign,
                group.neurons,
                group.outgoing.edges,
                group.outgoing.contacts,
            )
        })
        .collect()
}

#[test]
fn builds_the_expected_graph() {
    let directory = tempfile::tempdir().unwrap();
    let (manifest, file) = build(directory.path(), &default_policy());

    assert_eq!(file.body_ids(), [10, 20, 40, 50, 60, 70, 80]);
    let graph = file.graph();
    assert_eq!(graph.row_ptr(), [0, 3, 5, 6, 7, 8, 9, 10]);
    assert_eq!(graph.targets(), [0, 1, 6, 0, 6, 0, 0, 5, 6, 6]);
    assert_eq!(graph.counts(), [4, 5, 300, -3, -6, 1, 2, 1, 7, 1]);

    // Under `shiu` no neuron is modulatory, so the second edge set is empty.
    assert_eq!(file.modulatory().neuron_count(), 7);
    assert_eq!(file.modulatory().edge_count(), 0);
    assert_eq!(manifest.edges.modulatory, tally(0, 0));

    assert_eq!(manifest.format_version, 2);
    assert_eq!(manifest.dataset, "test-v1");
    assert_eq!(manifest.identity.len(), 64);
    let roles: Vec<&str> = manifest.sources.iter().map(|s| s.role.as_str()).collect();
    assert_eq!(roles, ["weights", "annotations", "transmitters"]);
    assert_eq!(manifest.sources[0].name, "weights.feather");

    assert_eq!(manifest.neurons.source_rows, 9);
    assert_eq!(manifest.neurons.kept, 7);
    assert_eq!(manifest.neurons.removed.len(), 1);
    assert_eq!(manifest.neurons.removed[0].rule, "no_superclass");
    assert_eq!(manifest.neurons.removed[0].neurons, 2);

    assert_eq!(manifest.edges.source, tally(12, 341));
    assert_eq!(
        removed(&manifest),
        [
            ("endpoint_not_kept", 2, 11),
            ("self_connection", 0, 0),
            ("below_min_contacts", 0, 0),
            ("zero_sign", 0, 0)
        ]
    );
    assert_eq!(manifest.edges.kept, tally(10, 330));
    assert_eq!(manifest.edges.excitatory, tally(8, 321));
    assert_eq!(manifest.edges.inhibitory, tally(2, 9));
    assert_eq!(manifest.edges.max_contacts, 300);
    assert_eq!(
        groups(&manifest),
        [
            ("acetylcholine", 1, 1, 3, 309),
            ("gaba", -1, 1, 2, 9),
            ("histamine", 1, 1, 1, 1),
            ("dopamine", 1, 1, 1, 7),
            ("unclear", 1, 1, 1, 2),
            ("absent", 1, 2, 2, 2)
        ]
    );
    assert_eq!(
        effects(&manifest),
        [
            "excitatory",
            "inhibitory",
            "excitatory",
            "excitatory",
            "excitatory",
            "excitatory"
        ]
    );
}

#[test]
fn neuron_table_is_the_annotations_plus_five_columns() {
    let directory = tempfile::tempdir().unwrap();
    let (_, file) = build(directory.path(), &default_policy());
    let neurons = file.neurons();

    assert_eq!(
        neurons.column_names(),
        [
            "group",
            "bodyId",
            "type",
            "superclass",
            "class",
            "somaSide",
            "rootSide",
            "status",
            "statusLabel",
            "side",
            "role",
            "transmitter",
            "sign",
            "effect"
        ]
    );
    let batch = neurons.batch();
    let ids = batch.column_by_name("bodyId").unwrap();
    let ids = ids.as_any().downcast_ref::<Int64Array>().unwrap();
    assert_eq!(ids.values(), &[10, 20, 40, 50, 60, 70, 80]);
    let group = batch.column_by_name("group").unwrap();
    let group = group.as_any().downcast_ref::<Float64Array>().unwrap();
    assert_eq!(group.values(), &[10.0, 20.0, 40.0, 50.0, 60.0, 70.0, 80.0]);

    assert_eq!(
        strings(neurons, "type"),
        [
            Some("DNa02"),
            Some("DNa02"),
            Some("LB3c"),
            Some("LB3c"),
            None,
            Some("KC"),
            Some("MN9")
        ]
        .map(|value| value.map(str::to_owned))
    );
    // The dictionary-coded column arrives as plain text with the same values.
    assert_eq!(
        batch
            .schema()
            .field_with_name("statusLabel")
            .unwrap()
            .data_type(),
        &DataType::Utf8
    );
    assert_eq!(strings(neurons, "statusLabel"), strings(neurons, "status"));
    assert_eq!(strings(neurons, "status")[4].as_deref(), Some("Orphan"));

    assert_eq!(
        strings(neurons, "side"),
        some(&["L", "R", "L", "L", "U", "M", "R"])
    );
    assert_eq!(
        strings(neurons, "role"),
        [
            Some("descending"),
            Some("descending"),
            Some("sensory"),
            Some("sensory"),
            Some("sensory"),
            None,
            Some("motor")
        ]
        .map(|value| value.map(str::to_owned))
    );
    assert_eq!(
        strings(neurons, "transmitter"),
        some(&[
            "acetylcholine",
            "gaba",
            "histamine",
            "unclear",
            "absent",
            "dopamine",
            "absent"
        ])
    );
    let sign = batch.column_by_name("sign").unwrap();
    let sign = sign.as_any().downcast_ref::<Int8Array>().unwrap();
    assert_eq!(sign.values(), &[1, -1, 1, 1, 1, 1, 1]);
    assert_eq!(
        strings(neurons, "effect"),
        some(&[
            "excitatory",
            "inhibitory",
            "excitatory",
            "excitatory",
            "excitatory",
            "excitatory",
            "excitatory"
        ])
    );
}

#[test]
fn unit_table_groups_typed_edge_neurons() {
    let directory = tempfile::tempdir().unwrap();
    let (manifest, file) = build(directory.path(), &default_policy());
    let units = file.units();

    assert_eq!(
        units.column_names(),
        [
            "name",
            "role",
            "type",
            "side",
            "count",
            "selector",
            "superclass",
            "class",
            "transmitter"
        ]
    );
    assert_eq!(
        strings(units, "name"),
        some(&["DNa02@L", "DNa02@R", "MN9@R", "LB3c@L"])
    );
    assert_eq!(
        strings(units, "role"),
        some(&["descending", "descending", "motor", "sensory"])
    );
    let counts = units.batch().column_by_name("count").unwrap();
    let counts = counts.as_any().downcast_ref::<UInt32Array>().unwrap();
    assert_eq!(counts.values(), &[1, 1, 1, 2]);
    assert_eq!(
        strings(units, "class"),
        [None, None, None, Some("chemosensory|gustatory".to_owned())]
    );
    assert_eq!(
        strings(units, "transmitter"),
        some(&["acetylcholine", "gaba", "absent", "histamine|unclear"])
    );

    // Each stored selector picks exactly the unit's neurons.
    let selectors = strings(units, "selector");
    let rows = |unit: usize| {
        let selector = Selector::from_json(selectors[unit].as_deref().unwrap()).unwrap();
        file.neurons().select(&selector).unwrap()
    };
    assert_eq!(rows(0), [0]);
    assert_eq!(rows(1), [1]);
    assert_eq!(rows(2), [6]);
    assert_eq!(rows(3), [2, 3]);

    let role = |role: &str, neurons, units, neurons_without_unit| RoleAccount {
        role: role.to_owned(),
        neurons,
        units,
        neurons_without_unit,
    };
    assert_eq!(
        manifest.roles,
        [
            role("descending", 2, 2, 0),
            role("motor", 1, 1, 0),
            role("sensory", 3, 1, 1)
        ]
    );
}

#[test]
fn selectors_resolve_against_the_neuron_table() {
    let directory = tempfile::tempdir().unwrap();
    let (_, file) = build(directory.path(), &default_policy());
    let neurons = file.neurons();

    let both = Selector::new([("type", vec!["DNa02"])]);
    assert_eq!(neurons.select_exactly(&both, 2).unwrap(), [0, 1]);
    let left = Selector::new([("type", vec!["DNa02"]), ("side", vec!["L"])]);
    assert_eq!(neurons.select(&left).unwrap(), [0]);
    let sensory = Selector::new([("superclass", vec!["cb_sensory", "vnc_sensory"])]);
    assert_eq!(neurons.select(&sensory).unwrap(), [2, 3, 4]);

    assert!(neurons.select_exactly(&both, 3).is_err());
    assert!(
        neurons
            .select(&Selector::new([("sign", vec!["1"])]))
            .is_err()
    );
}

#[test]
fn applies_every_edge_rule_and_accounts_for_it() {
    let directory = tempfile::tempdir().unwrap();
    let policy = GraphPolicy {
        min_contacts: 2,
        self_connections: false,
        ..GraphPolicy::malecns(SignPolicy::cautious())
    };
    let (manifest, file) = build(directory.path(), &policy);

    let graph = file.graph();
    assert_eq!(graph.row_ptr(), [0, 2, 4, 4, 4, 4, 4, 4]);
    assert_eq!(graph.targets(), [1, 6, 0, 6]);
    assert_eq!(graph.counts(), [5, 300, -3, -6]);
    // Body 70 releases dopamine: its edge to body 80 is kept apart, unsigned.
    let modulatory = file.modulatory();
    assert_eq!(modulatory.row_ptr(), [0, 0, 0, 0, 0, 0, 1, 1]);
    assert_eq!(modulatory.targets(), [6]);
    assert_eq!(modulatory.counts(), [7]);

    assert_eq!(manifest.policy, policy);
    assert_eq!(manifest.edges.source, tally(12, 341));
    assert_eq!(
        removed(&manifest),
        [
            ("endpoint_not_kept", 2, 11),
            ("self_connection", 2, 5),
            ("below_min_contacts", 2, 2),
            ("zero_sign", 1, 2)
        ]
    );
    assert_eq!(manifest.edges.kept, tally(4, 314));
    assert_eq!(manifest.edges.excitatory, tally(2, 305));
    assert_eq!(manifest.edges.inhibitory, tally(2, 9));
    assert_eq!(manifest.edges.modulatory, tally(1, 7));
    // A group without a fast sign still reports the edges that left the graph.
    assert_eq!(
        groups(&manifest),
        [
            ("acetylcholine", 1, 1, 2, 305),
            ("gaba", -1, 1, 2, 9),
            ("histamine", -1, 1, 0, 0),
            ("dopamine", 0, 1, 1, 7),
            ("unclear", 0, 1, 1, 2),
            ("absent", 0, 2, 0, 0)
        ]
    );
    assert_eq!(
        effects(&manifest),
        [
            "excitatory",
            "inhibitory",
            "inhibitory",
            "modulatory",
            "none",
            "none"
        ]
    );
    assert_eq!(
        strings(file.neurons(), "effect"),
        some(&[
            "excitatory",
            "inhibitory",
            "inhibitory",
            "none",
            "none",
            "modulatory",
            "none"
        ])
    );
    let modulatory = Selector::new([("effect", vec!["modulatory"])]);
    assert_eq!(file.neurons().select(&modulatory).unwrap(), [5]);
    let sign = file
        .neurons()
        .batch()
        .column_by_name("sign")
        .unwrap()
        .clone();
    let sign = sign.as_any().downcast_ref::<Int8Array>().unwrap();
    assert_eq!(sign.values(), &[1, -1, -1, 0, 0, 0, 0]);
}

#[test]
fn other_neuron_rules_keep_other_bodies() {
    for (rule, name) in [
        (NeuronRule::Traced, "status_not_traced"),
        (NeuronRule::Typed, "no_type"),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let policy = GraphPolicy {
            neurons: rule,
            ..default_policy()
        };
        let (manifest, file) = build(directory.path(), &policy);
        // Body 60 (untyped, an orphan) goes and body 90 (no superclass) comes in.
        assert_eq!(file.body_ids(), [10, 20, 40, 50, 70, 80, 90]);
        assert_eq!(manifest.neurons.removed[0].rule, name);
        assert_eq!(manifest.neurons.removed[0].neurons, 2);
        assert_eq!(removed(&manifest)[0], ("endpoint_not_kept", 3, 12));
        assert_eq!(manifest.edges.kept, tally(9, 329));
        // Body 90 has no superclass, so it has no role and joins no unit.
        assert_eq!(strings(file.neurons(), "role")[6], None);
        assert_eq!(
            strings(file.neurons(), "transmitter")[6].as_deref(),
            Some("serotonin")
        );
    }
}

#[test]
fn a_type_override_takes_precedence_over_the_transmitter() {
    let directory = tempfile::tempdir().unwrap();
    let mut sign = SignPolicy::shiu();
    sign.name = "shiu-dna02-inhibits".to_owned();
    sign.by_type.insert("DNa02".to_owned(), Effect::Inhibitory);
    let (manifest, file) = build(directory.path(), &GraphPolicy::malecns(sign));

    assert_eq!(file.graph().counts(), [-4, -5, -300, -3, -6, 1, 2, 1, 7, 1]);
    assert_eq!(groups(&manifest)[0], ("acetylcholine", -1, 1, 3, 309));
    assert_eq!(
        manifest.policy.label(),
        "superclass-shiu-dna02-inhibits-min1"
    );
}

#[test]
fn a_type_can_be_made_modulatory_and_a_transmitter_can_hold_two_effects() {
    let directory = tempfile::tempdir().unwrap();
    let mut sign = SignPolicy::shiu();
    sign.name = "lb3c-modulates".to_owned();
    // Bodies 40 (histamine) and 50 (unclear) are LB3c; body 60 is absent like 80.
    sign.by_type.insert("LB3c".to_owned(), Effect::Modulatory);
    sign.by_type.insert("MN9".to_owned(), Effect::None);
    let (manifest, file) = build(directory.path(), &GraphPolicy::malecns(sign));

    let graph = file.graph();
    assert_eq!(graph.row_ptr(), [0, 3, 5, 5, 5, 6, 7, 7]);
    assert_eq!(graph.targets(), [0, 1, 6, 0, 6, 5, 6]);
    assert_eq!(graph.counts(), [4, 5, 300, -3, -6, 1, 7]);
    let modulatory = file.modulatory();
    assert_eq!(modulatory.row_ptr(), [0, 0, 0, 1, 2, 2, 2, 2]);
    assert_eq!(modulatory.targets(), [0, 0]);
    assert_eq!(modulatory.counts(), [1, 2]);

    assert_eq!(removed(&manifest)[3], ("zero_sign", 1, 1));
    assert_eq!(manifest.edges.kept, tally(7, 326));
    assert_eq!(manifest.edges.modulatory, tally(2, 3));
    // Within a transmitter the groups go: inhibitory, none, modulatory, excitatory.
    assert_eq!(
        groups(&manifest),
        [
            ("acetylcholine", 1, 1, 3, 309),
            ("gaba", -1, 1, 2, 9),
            ("histamine", 0, 1, 1, 1),
            ("dopamine", 1, 1, 1, 7),
            ("unclear", 0, 1, 1, 2),
            ("absent", 0, 1, 1, 1),
            ("absent", 1, 1, 1, 1)
        ]
    );
    assert_eq!(
        effects(&manifest),
        [
            "excitatory",
            "inhibitory",
            "modulatory",
            "excitatory",
            "modulatory",
            "none",
            "excitatory"
        ]
    );
}

#[test]
fn refuses_invalid_policies() {
    let directory = tempfile::tempdir().unwrap();
    let sources = common::standard_malecns(directory.path());
    let output = directory.path().join("out.graph");
    let attempt = |policy: &GraphPolicy| build_malecns("test-v1", &sources, policy, &output);

    let mut sign = SignPolicy::shiu();
    sign.by_type.insert("NoSuchType".to_owned(), Effect::None);
    let error = attempt(&GraphPolicy::malecns(sign)).unwrap_err();
    assert!(matches!(error, DataError::Policy(_)), "{error}");
    assert!(error.to_string().contains("NoSuchType"), "{error}");

    assert!(matches!(
        attempt(&GraphPolicy::flywire()),
        Err(DataError::Policy(_))
    ));
    let listed = GraphPolicy {
        neurons: NeuronRule::Listed,
        ..default_policy()
    };
    assert!(matches!(attempt(&listed), Err(DataError::Policy(_))));
    let zero = GraphPolicy {
        min_contacts: 0,
        ..default_policy()
    };
    assert!(matches!(attempt(&zero), Err(DataError::Policy(_))));
    assert!(!output.exists(), "a refused build leaves no file");
}

#[test]
fn building_twice_gives_identical_bytes() {
    let directory = tempfile::tempdir().unwrap();
    let sources = common::standard_malecns(directory.path());
    let policy = default_policy();
    let first = directory.path().join("first.graph");
    let second = directory.path().join("second.graph");
    let one = build_malecns("test-v1", &sources, &policy, &first).unwrap();
    let two = build_malecns("test-v1", &sources, &policy, &second).unwrap();

    assert_eq!(
        std::fs::read(&first).unwrap(),
        std::fs::read(&second).unwrap()
    );
    assert_eq!(one, two);
    assert_eq!(
        GraphFile::open(&first).unwrap().id(),
        GraphFile::open(&second).unwrap().id()
    );
    assert!(!directory.path().join("first.graph.part").exists());

    // A different policy is a different graph: another identity and another file id.
    let third = directory.path().join("third.graph");
    let other = GraphPolicy::malecns(SignPolicy::cautious());
    let three = build_malecns("test-v1", &sources, &other, &third).unwrap();
    assert_ne!(three.identity, one.identity);
    assert_ne!(
        GraphFile::open(&third).unwrap().id(),
        GraphFile::open(&first).unwrap().id()
    );
}

/// Builds with one part of the standard source set replaced, expecting a failure
/// that names the problem.
fn expect_source_error(
    bodies: &[common::Body],
    transmitters: &[(i64, Option<&str>)],
    weights: &[(i64, i64, i64)],
    expected: &str,
) {
    let directory = tempfile::tempdir().unwrap();
    let sources = common::write_malecns(directory.path(), bodies, transmitters, weights);
    let output = directory.path().join("out.graph");
    let error = build_malecns("test-v1", &sources, &default_policy(), &output).unwrap_err();
    assert!(matches!(error, DataError::Source { .. }), "{error}");
    assert!(
        error.to_string().contains(expected),
        "'{error}' lacks '{expected}'"
    );
    assert!(!output.exists(), "a failed build leaves no file");
}

#[test]
fn refuses_source_tables_it_cannot_trust() {
    let (bodies, transmitters, weights) =
        (common::bodies(), common::transmitters(), common::weights());

    let mut repeated = weights.clone();
    repeated.push((20, 10, 8));
    expect_source_error(
        &bodies,
        &transmitters,
        &repeated,
        "20 -> 10 appears more than once",
    );

    let mut empty = weights.clone();
    empty[0].2 = 0;
    expect_source_error(&bodies, &transmitters, &empty, "10 -> 20 has a weight of 0");

    let mut negative = weights.clone();
    negative[1].2 = -3;
    expect_source_error(
        &bodies,
        &transmitters,
        &negative,
        "20 -> 10 has a weight of -3",
    );

    let mut huge = weights.clone();
    huge[0].2 = 32_768;
    expect_source_error(&bodies, &transmitters, &huge, "10 -> 20 has 32768 contacts");

    let mut unknown = transmitters.clone();
    unknown[0].1 = Some("glycine");
    expect_source_error(&bodies, &unknown, &weights, "unknown transmitter 'glycine'");

    // Body 999 is not a kept neuron, but an unknown name anywhere is refused.
    let mut stray = transmitters.clone();
    stray[8].1 = Some("glycine");
    expect_source_error(
        &bodies,
        &stray,
        &weights,
        "body 999 has the unknown transmitter",
    );

    let mut twice = transmitters.clone();
    twice.push((10, Some("gaba")));
    expect_source_error(&bodies, &twice, &weights, "body 10 appears more than once");

    let mut clash = bodies.clone();
    clash[1].id = 20;
    expect_source_error(
        &clash,
        &transmitters,
        &weights,
        "bodyId 20 appears more than once",
    );
}

#[test]
fn the_largest_count_that_fits_is_accepted() {
    let directory = tempfile::tempdir().unwrap();
    let mut weights = common::weights();
    weights[1].2 = 32_767;
    let sources = common::write_malecns(
        directory.path(),
        &common::bodies(),
        &common::transmitters(),
        &weights,
    );
    let output = directory.path().join("out.graph");
    build_malecns("test-v1", &sources, &default_policy(), &output).unwrap();
    let file = GraphFile::open(&output).unwrap();
    assert_eq!(file.graph().out_edges(1), (&[0, 6][..], &[-32_767, -6][..]));
}

#[test]
fn reports_missing_files_and_columns() {
    let directory = tempfile::tempdir().unwrap();
    let mut sources = common::standard_malecns(directory.path());
    let output = directory.path().join("out.graph");

    // The weights table offered as the transmitter table lacks its columns.
    sources.transmitters = sources.weights.clone();
    let error = build_malecns("test-v1", &sources, &default_policy(), &output).unwrap_err();
    assert!(error.to_string().contains("no column 'body'"), "{error}");

    sources.weights = directory.path().join("missing.feather");
    let error = build_malecns("test-v1", &sources, &default_policy(), &output).unwrap_err();
    assert!(matches!(error, DataError::Io { .. }), "{error}");

    // A file that is not Feather at all.
    let sources = common::standard_malecns(directory.path());
    std::fs::write(&sources.annotations, b"not a feather file").unwrap();
    let error = build_malecns("test-v1", &sources, &default_policy(), &output).unwrap_err();
    assert!(matches!(error, DataError::Decode { .. }), "{error}");
}

#[test]
fn the_summary_reports_the_build_for_people() {
    let directory = tempfile::tempdir().unwrap();
    let policy = GraphPolicy {
        min_contacts: 2,
        self_connections: false,
        ..GraphPolicy::malecns(SignPolicy::cautious())
    };
    let (manifest, _) = build(directory.path(), &policy);
    let expected = format!(
        "\
test-v1 (superclass-cautious-min2-noself)
  neurons   7 kept of 9 (removed: 2 no_superclass)
  edges     4 kept of 12, carrying 314 of 341 contacts
            removed 2 edges (11 contacts): endpoint_not_kept
            removed 2 edges (5 contacts): self_connection
            removed 2 edges (2 contacts): below_min_contacts
            removed 1 edges (2 contacts): zero_sign
            2 excitatory, 2 inhibitory, at most 300 contacts on one edge
            1 more edges (7 contacts) kept apart as modulatory
  signs     group, sign, neurons, outgoing edges
            acetylcholine   +1         1            2
            gaba            -1         1            2
            histamine       -1         1            0
            dopamine       mod         1            1
            unclear          0         1            1
            absent           0         2            0
  units     descending  2 units over 2 neurons; 0 more have no type
            motor       1 units over 1 neurons; 0 more have no type
            sensory     1 units over 2 neurons; 1 more have no type
  identity  {}",
        manifest.identity
    );
    assert_eq!(manifest.summary(), expected);
    assert_eq!(Manifest::from_json(&manifest.to_json()).unwrap(), manifest);
}
