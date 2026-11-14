//! A damaged graph file must be refused: by its hashes when bytes change, and by the
//! checks on its contents when the hashes are valid but the contents are not.

mod common;

use std::path::Path;

use drosophila_core::data::container::{self, Container, Section};
use drosophila_core::data::{DataError, GraphFile, GraphPolicy, SignPolicy, build_malecns};

const TAGS: [&str; 10] = [
    "row_ptr",
    "targets",
    "counts",
    "mod_row_ptr",
    "mod_targets",
    "mod_counts",
    "body_ids",
    "neurons",
    "units",
    "manifest",
];

fn built(directory: &Path, name: &str, bodies: &[common::Body]) -> Vec<u8> {
    built_with(directory, name, bodies, SignPolicy::shiu())
}

fn built_with(directory: &Path, name: &str, bodies: &[common::Body], sign: SignPolicy) -> Vec<u8> {
    let sources = directory.join(name);
    std::fs::create_dir(&sources).unwrap();
    let sources = common::write_malecns(
        &sources,
        bodies,
        &common::transmitters(),
        &common::weights(),
    );
    let output = directory.join(format!("{name}.graph"));
    let policy = GraphPolicy::malecns(sign);
    build_malecns("test-v1", &sources, &policy, &output).unwrap();
    std::fs::read(output).unwrap()
}

fn open(bytes: Vec<u8>) -> Result<GraphFile, DataError> {
    GraphFile::from_bytes(Path::new("test.graph"), bytes)
}

/// The sections of a valid file, in order.
fn sections(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let container = Container::decode(Path::new("test.graph"), bytes.to_vec()).unwrap();
    let tags: Vec<String> = container.tags().map(str::to_owned).collect();
    tags.into_iter()
        .map(|tag| {
            let bytes = container.section(&tag).unwrap().to_vec();
            (tag, bytes)
        })
        .collect()
}

/// Reassembles sections into a container whose hashes are all valid.
fn reassemble(
    neurons: u64,
    edges: u64,
    modulatory: u64,
    sections: &[(String, Vec<u8>)],
) -> Vec<u8> {
    let sections: Vec<Section<'_>> = sections
        .iter()
        .map(|(tag, bytes)| Section { tag, bytes })
        .collect();
    container::encode(neurons, edges, modulatory, &sections)
}

/// Opens a copy of a valid file with one section edited and every hash recomputed,
/// and returns the error message. The file has `edges` fast edges and `modulatory`
/// modulatory ones.
fn refused_with(
    bytes: &[u8],
    (edges, modulatory): (u64, u64),
    tag: &str,
    edit: impl FnOnce(&mut Vec<u8>),
) -> String {
    let mut parts = sections(bytes);
    let part = parts.iter_mut().find(|(name, _)| name == tag).unwrap();
    edit(&mut part.1);
    let error = open(reassemble(7, edges, modulatory, &parts)).unwrap_err();
    assert!(matches!(error, DataError::Corrupt { .. }), "{error}");
    error.to_string()
}

/// As [`refused_with`], for the standard file: ten fast edges and no modulatory ones.
fn refused(bytes: &[u8], tag: &str, edit: impl FnOnce(&mut Vec<u8>)) -> String {
    refused_with(bytes, (10, 0), tag, edit)
}

#[test]
fn a_built_file_has_the_ten_sections_in_order() {
    let directory = tempfile::tempdir().unwrap();
    let bytes = built(directory.path(), "standard", &common::bodies());
    let parts = sections(&bytes);
    let tags: Vec<&str> = parts.iter().map(|(tag, _)| tag.as_str()).collect();
    assert_eq!(tags, TAGS);
    // Reassembling the untouched sections gives the same bytes back.
    assert_eq!(reassemble(7, 10, 0, &parts), bytes);
    open(bytes).unwrap();
}

#[test]
fn refuses_valid_hashes_over_invalid_modulatory_edges() {
    let directory = tempfile::tempdir().unwrap();
    // Under `cautious` the file has six fast edges and one modulatory edge, from
    // neuron 5 (body 70, dopamine) to neuron 6 with 7 contacts.
    let good = built_with(
        directory.path(),
        "cautious",
        &common::bodies(),
        SignPolicy::cautious(),
    );
    let sizes = (6, 1);
    let parts = sections(&good);
    assert_eq!(reassemble(7, 6, 1, &parts), good);
    let section = |tag: &str| &parts.iter().find(|(name, _)| name == tag).unwrap().1;
    assert_eq!(section("mod_targets"), &[6, 0, 0, 0]);
    assert_eq!(section("mod_counts"), &[7, 0]);

    let message = refused_with(&good, sizes, "mod_counts", |bytes| bytes[0] = 0);
    assert!(
        message.contains("the modulatory edges") && message.contains("contact count of zero"),
        "{message}"
    );

    // 0x8000 is a valid unsigned count in the file's type but above the limit.
    let message = refused_with(&good, sizes, "mod_counts", |bytes| {
        *bytes = vec![0x00, 0x80];
    });
    assert!(message.contains("more than 32,767 contacts"), "{message}");

    let message = refused_with(&good, sizes, "mod_targets", |bytes| bytes[0] = 7);
    assert!(message.contains("does not exist"), "{message}");

    // Hand the edge to neuron 4, which has no effect: rows 5 onward now start at 1.
    let message = refused_with(&good, sizes, "mod_row_ptr", |bytes| bytes[20] = 1);
    assert!(
        message.contains("neuron 4 is none and has modulatory edges"),
        "{message}"
    );

    let message = refused_with(&good, sizes, "mod_counts", |bytes| bytes[0] = 8);
    assert!(message.contains("totals do not match"), "{message}");

    // The header's count of modulatory edges decides the section lengths.
    let error = open(reassemble(7, 6, 0, &parts)).unwrap_err().to_string();
    assert!(
        error.contains("section 'mod_counts' has 2 bytes"),
        "{error}"
    );
}

#[test]
fn refuses_a_neuron_whose_edges_disagree_with_its_effect() {
    let directory = tempfile::tempdir().unwrap();
    let good = built(directory.path(), "standard", &common::bodies());

    // Row 0 is neuron 0, excitatory, with counts 4, 5 and 300: negate the first.
    let message = refused(&good, "counts", |bytes| {
        bytes[..2].copy_from_slice(&(-4i16).to_le_bytes());
    });
    assert!(
        message.contains("neuron 0 is excitatory and has a fast edge of another sign"),
        "{message}"
    );

    // The neuron table of a build under another policy: its effects do not describe
    // this file's edges.
    let cautious = built_with(
        directory.path(),
        "cautious",
        &common::bodies(),
        SignPolicy::cautious(),
    );
    let other_neurons = sections(&cautious)
        .into_iter()
        .find(|(tag, _)| tag == "neurons")
        .unwrap()
        .1;
    let message = refused(&good, "neurons", |bytes| *bytes = other_neurons);
    assert!(
        message.contains("neuron 2 is inhibitory and has a fast edge of another sign"),
        "{message}"
    );
}

#[test]
fn refuses_a_change_to_any_byte() {
    let directory = tempfile::tempdir().unwrap();
    let good = built(directory.path(), "standard", &common::bodies());
    for index in 0..good.len() {
        let mut bad = good.clone();
        bad[index] ^= 0x10;
        assert!(open(bad).is_err(), "a flip of byte {index} was accepted");
    }
}

#[test]
fn refuses_a_truncated_file_and_a_file_that_is_something_else() {
    let directory = tempfile::tempdir().unwrap();
    let good = built(directory.path(), "standard", &common::bodies());
    for length in [0, 7, 64, good.len() / 2, good.len() - 1] {
        assert!(open(good[..length].to_vec()).is_err());
    }
    let error =
        open(b"PAR1 this is some other file, long enough to hold a header........".to_vec())
            .unwrap_err();
    assert!(error.to_string().contains("magic"), "{error}");

    let missing = GraphFile::open(&directory.path().join("missing.graph")).unwrap_err();
    assert!(matches!(missing, DataError::Io { .. }), "{missing}");
}

#[test]
fn refuses_valid_hashes_over_an_invalid_graph() {
    let directory = tempfile::tempdir().unwrap();
    let good = built(directory.path(), "standard", &common::bodies());

    // Row 0 targets are 0, 1, 6: swapping the first two unsorts the row.
    let message = refused(&good, "targets", |bytes| bytes.swap(0, 4));
    assert!(message.contains("not strictly ascending"), "{message}");

    let message = refused(&good, "targets", |bytes| bytes[8] = 99);
    assert!(message.contains("does not exist"), "{message}");

    let message = refused(&good, "counts", |bytes| bytes[..2].fill(0));
    assert!(message.contains("contact count of zero"), "{message}");

    // -32,768 fits the file's type but is one more than a count may be.
    let message = refused(&good, "counts", |bytes| {
        bytes[..2].copy_from_slice(&i16::MIN.to_le_bytes());
    });
    assert!(message.contains("more than 32,767 contacts"), "{message}");

    let message = refused(&good, "row_ptr", |bytes| bytes[4] = 9);
    assert!(message.contains("row pointer"), "{message}");

    let message = refused(&good, "counts", |bytes| bytes.truncate(18));
    assert!(
        message.contains("section 'counts' has 18 bytes"),
        "{message}"
    );
}

#[test]
fn refuses_parts_that_do_not_belong_together() {
    let directory = tempfile::tempdir().unwrap();
    let good = built(directory.path(), "standard", &common::bodies());

    // Swap the identifiers of neurons 0 and 1: no longer ascending.
    let message = refused(&good, "body_ids", |bytes| {
        let (first, second) = bytes.split_at_mut(8);
        first.swap_with_slice(&mut second[..8]);
    });
    assert!(message.contains("not ascending"), "{message}");

    // Rename neuron 0 from 10 to 11: still ascending, but not the table's neuron.
    let message = refused(&good, "body_ids", |bytes| bytes[0] = 11);
    assert!(
        message.contains("does not list the graph's neurons"),
        "{message}"
    );

    // A changed magnitude: the contact total no longer matches.
    let message = refused(&good, "counts", |bytes| bytes[0] = 5);
    assert!(message.contains("totals do not match"), "{message}");

    let message = refused(&good, "manifest", |bytes| {
        let text = String::from_utf8(bytes.clone()).unwrap();
        *bytes = text
            .replace("\"contacts\": 11", "\"contacts\": 12")
            .into_bytes();
    });
    assert!(message.contains("totals do not match"), "{message}");

    let message = refused(&good, "manifest", |bytes| bytes.truncate(40));
    assert!(message.contains("the manifest"), "{message}");

    let message = refused(&good, "neurons", |bytes| bytes.truncate(100));
    assert!(message.contains("neurons table"), "{message}");

    // The unit table of a build in which one of the two LB3c neurons has no type:
    // its LB3c@L unit counts one neuron where this file's neuron table has two.
    let mut bodies = common::bodies();
    bodies[0].kind = None;
    let other = built(directory.path(), "other", &bodies);
    let other_units = sections(&other)
        .into_iter()
        .find(|(tag, _)| tag == "units")
        .unwrap()
        .1;
    let message = refused(&good, "units", |bytes| *bytes = other_units);
    assert!(
        message.contains("unit 'LB3c@L'") && message.contains("expected 1"),
        "{message}"
    );
}

#[test]
fn refuses_a_file_with_a_section_missing() {
    let directory = tempfile::tempdir().unwrap();
    let good = built(directory.path(), "standard", &common::bodies());
    for tag in TAGS {
        let mut parts = sections(&good);
        parts.retain(|(name, _)| name != tag);
        let error = open(reassemble(7, 10, 0, &parts)).unwrap_err().to_string();
        assert!(error.contains(&format!("no '{tag}' section")), "{error}");
    }
}
