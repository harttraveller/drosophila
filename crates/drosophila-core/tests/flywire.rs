//! Builds graph files from a small FlyWire-shaped source set.

mod common;

use std::path::Path;

use arrow_array::{Array, BooleanArray, Int8Array};
use common::Connection;
use drosophila_core::data::{
    DataError, FlyWireSources, GraphFile, GraphPolicy, SignPolicy, Tally, build_flywire,
};

/// The neuron list is deliberately not in identifier order: index 0 is neuron 300.
const IDS: [i64; 3] = [300, 100, 200];

fn connection(pre: i64, post: i64, contacts: i64, sign: i64) -> Connection {
    Connection {
        pre,
        post,
        contacts,
        sign,
    }
}

/// 300 -> 100 (4, excitatory), 100 -> 200 (2, inhibitory), 100 -> 300 (3, inhibitory).
/// Neuron 200 has no outgoing edge.
fn connections() -> Vec<Connection> {
    vec![
        connection(0, 1, 4, 1),
        connection(1, 2, 2, -1),
        connection(1, 0, 3, -1),
    ]
}

fn attempt(directory: &Path, connections: &[Connection]) -> Result<GraphFile, DataError> {
    let sources = common::write_flywire(directory, &IDS, connections);
    let output = directory.join("out.graph");
    build_flywire("test-fw", &sources, &GraphPolicy::flywire(), &output)?;
    GraphFile::open(&output)
}

#[test]
fn builds_the_expected_graph() {
    let directory = tempfile::tempdir().unwrap();
    let file = attempt(directory.path(), &connections()).unwrap();

    // Stored in identifier order: rows are neurons 100, 200, 300.
    assert_eq!(file.body_ids(), [100, 200, 300]);
    let graph = file.graph();
    assert_eq!(graph.row_ptr(), [0, 2, 2, 3]);
    assert_eq!(graph.targets(), [1, 2, 0]);
    assert_eq!(graph.counts(), [-2, -3, 4]);

    let neurons = file.neurons();
    assert_eq!(
        neurons.column_names(),
        ["bodyId", "Completed", "sign", "effect"]
    );
    let effect: Vec<Option<&str>> = neurons.strings("effect").unwrap().iter().collect();
    assert_eq!(
        effect,
        [Some("inhibitory"), Some("none"), Some("excitatory")]
    );
    assert_eq!(file.modulatory().edge_count(), 0);
    assert_eq!(manifest_of(&file).edges.modulatory.edges, 0);
    let sign = neurons.batch().column_by_name("sign").unwrap();
    let sign = sign.as_any().downcast_ref::<Int8Array>().unwrap();
    assert_eq!(sign.values(), &[-1, 0, 1]);
    let completed = neurons.batch().column_by_name("Completed").unwrap();
    let completed = completed.as_any().downcast_ref::<BooleanArray>().unwrap();
    assert_eq!(completed.true_count(), 3);
    assert!(file.units().is_empty());

    let manifest = file.manifest();
    assert_eq!(manifest.dataset, "test-fw");
    assert_eq!(manifest.policy, GraphPolicy::flywire());
    let roles: Vec<&str> = manifest.sources.iter().map(|s| s.role.as_str()).collect();
    assert_eq!(roles, ["neurons", "connectivity"]);
    assert_eq!(manifest.neurons.source_rows, 3);
    assert_eq!(manifest.neurons.kept, 3);
    assert!(manifest.neurons.removed.is_empty());
    let tally = |edges, contacts| Tally { edges, contacts };
    assert_eq!(manifest.edges.source, tally(3, 9));
    assert_eq!(manifest.edges.kept, tally(3, 9));
    assert_eq!(manifest.edges.excitatory, tally(1, 4));
    assert_eq!(manifest.edges.inhibitory, tally(2, 5));
    let rules: Vec<&str> = manifest
        .edges
        .removed
        .iter()
        .map(|r| r.rule.as_str())
        .collect();
    assert_eq!(
        rules,
        ["self_connection", "below_min_contacts", "zero_sign"]
    );
    let groups: Vec<(&str, i8, u64, u64)> = manifest
        .sign_groups
        .iter()
        .map(|g| (g.label.as_str(), g.sign, g.neurons, g.outgoing.contacts))
        .collect();
    assert_eq!(
        groups,
        [
            ("inhibitory", -1, 1, 5),
            ("no_outputs", 0, 1, 0),
            ("excitatory", 1, 1, 4)
        ]
    );
    assert!(manifest.roles.is_empty());
}

#[test]
fn a_minimum_contact_count_removes_weak_edges() {
    let directory = tempfile::tempdir().unwrap();
    let sources = common::write_flywire(directory.path(), &IDS, &connections());
    let output = directory.path().join("out.graph");
    let policy = GraphPolicy {
        min_contacts: 3,
        ..GraphPolicy::flywire()
    };
    let manifest = build_flywire("test-fw", &sources, &policy, &output).unwrap();
    let file = GraphFile::open(&output).unwrap();
    assert_eq!(file.graph().row_ptr(), [0, 1, 1, 2]);
    assert_eq!(file.graph().counts(), [-3, 4]);
    assert_eq!(manifest.edges.removed[1].rule, "below_min_contacts");
    assert_eq!(manifest.edges.removed[1].tally.contacts, 2);
    assert_eq!(policy.label(), "listed-published-min3");
}

#[test]
fn building_twice_gives_identical_bytes() {
    let directory = tempfile::tempdir().unwrap();
    let sources = common::write_flywire(directory.path(), &IDS, &connections());
    let policy = GraphPolicy::flywire();
    let first = directory.path().join("first.graph");
    let second = directory.path().join("second.graph");
    build_flywire("test-fw", &sources, &policy, &first).unwrap();
    build_flywire("test-fw", &sources, &policy, &second).unwrap();
    assert_eq!(
        std::fs::read(first).unwrap(),
        std::fs::read(second).unwrap()
    );
}

fn expect_source_error(connections: &[Connection], expected: &str) {
    let directory = tempfile::tempdir().unwrap();
    let error = attempt(directory.path(), connections).unwrap_err();
    assert!(matches!(error, DataError::Source { .. }), "{error}");
    assert!(
        error.to_string().contains(expected),
        "'{error}' lacks '{expected}'"
    );
}

#[test]
fn refuses_connectivity_it_cannot_trust() {
    let mut mixed = connections();
    mixed.push(connection(1, 1, 1, 1));
    expect_source_error(&mixed, "outgoing edges of both signs");

    let mut repeated = connections();
    repeated.push(connection(0, 1, 9, 1));
    expect_source_error(&repeated, "300 -> 100 appears more than once");

    let mut unsigned = connections();
    unsigned[0].sign = 0;
    expect_source_error(&unsigned, "a sign of 0");

    let mut empty = connections();
    empty[0].contacts = 0;
    expect_source_error(&empty, "a contact count of 0");
}

/// A change to the seven columns of the connectivity table.
type Edit = fn(&mut [Vec<i64>; 7]);

/// Writes the standard set, then replaces the connectivity table with one whose
/// columns are given directly, so that inconsistent rows can be expressed.
fn with_raw_connectivity(directory: &Path, edit: Edit) -> FlyWireSources {
    use arrow_array::{ArrayRef, Int64Array, RecordBatch};
    use std::sync::Arc;

    let sources = common::write_flywire(directory, &IDS, &connections());
    let batch = common::connectivity(&IDS, &connections());
    let mut columns: [Vec<i64>; 7] = std::array::from_fn(|index| {
        let column = batch
            .column(index)
            .as_any()
            .downcast_ref::<Int64Array>()
            .unwrap();
        column.values().to_vec()
    });
    edit(&mut columns);
    let schema = batch.schema();
    let names = schema.fields().iter().map(|field| field.name().as_str());
    let edited = RecordBatch::try_from_iter(
        names.zip(
            columns
                .into_iter()
                .map(|c| Arc::new(Int64Array::from(c)) as ArrayRef),
        ),
    )
    .unwrap();
    common::write_parquet(&sources.connectivity, &edited);
    sources
}

#[test]
fn refuses_rows_that_contradict_themselves() {
    let cases: [(Edit, &str); 3] = [
        // The identifier says 100 but the index says neuron 300.
        (|columns| columns[2][1] = 0, "index 0 is not neuron 100"),
        (|columns| columns[3][0] = 7, "index 7 is not neuron 100"),
        (
            |columns| columns[6][2] = 3,
            "signed count 3 is not sign times count",
        ),
    ];
    for (edit, expected) in cases {
        let directory = tempfile::tempdir().unwrap();
        let sources = with_raw_connectivity(directory.path(), edit);
        let output = directory.path().join("out.graph");
        let error =
            build_flywire("test-fw", &sources, &GraphPolicy::flywire(), &output).unwrap_err();
        assert!(
            error.to_string().contains(expected),
            "'{error}' lacks '{expected}'"
        );
    }
}

#[test]
fn refuses_a_bad_neuron_list_or_policy() {
    let directory = tempfile::tempdir().unwrap();
    let sources = common::write_flywire(directory.path(), &IDS, &connections());
    let output = directory.path().join("out.graph");
    let attempt = |policy: &GraphPolicy| build_flywire("test-fw", &sources, policy, &output);

    let malecns = GraphPolicy::malecns(SignPolicy::shiu());
    assert!(matches!(attempt(&malecns), Err(DataError::Policy(_))));

    for (contents, expected) in [
        ("id,Completed\n300,True\n", "the header is 'id,Completed'"),
        (
            ",Completed\n300,True\n100,Yes\n",
            "line 3: cannot read '100,Yes'",
        ),
        (
            ",Completed\n300,True\n300,True\n200,True\n",
            "neuron 300 appears more than once",
        ),
    ] {
        std::fs::write(&sources.neurons, contents).unwrap();
        let error = attempt(&GraphPolicy::flywire()).unwrap_err();
        assert!(
            error.to_string().contains(expected),
            "'{error}' lacks '{expected}'"
        );
    }
}

fn manifest_of(file: &GraphFile) -> &drosophila_core::data::Manifest {
    file.manifest()
}
