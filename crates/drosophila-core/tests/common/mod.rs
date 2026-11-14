//! Small hand-made source tables in the shapes of the real ones, and helpers to
//! write them to disk the way the publishers do (compressed Feather and Parquet).

#![allow(dead_code)] // Each test file uses a different part of this module.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arrow_array::types::Int8Type;
use arrow_array::{ArrayRef, DictionaryArray, Float64Array, Int64Array, RecordBatch, StringArray};
use arrow_ipc::CompressionType;
use arrow_ipc::writer::{FileWriter, IpcWriteOptions};
use drosophila_core::data::{
    FlyWireSources, GraphFile, GraphPolicy, MaleCnsSources, SignPolicy, build_malecns,
};
use parquet::arrow::ArrowWriter;
use parquet::basic::{BrotliLevel, Compression};
use parquet::file::properties::WriterProperties;

/// Writes record batches as an LZ4-compressed Feather file, as the MaleCNS files are.
pub fn write_feather(path: &Path, batches: &[RecordBatch]) {
    let options = IpcWriteOptions::default()
        .try_with_compression(Some(CompressionType::LZ4_FRAME))
        .unwrap();
    let file = File::create(path).unwrap();
    let mut writer = FileWriter::try_new_with_options(file, &batches[0].schema(), options).unwrap();
    for batch in batches {
        writer.write(batch).unwrap();
    }
    writer.finish().unwrap();
}

/// Writes a record batch as a Brotli-compressed Parquet file, as the FlyWire files are.
pub fn write_parquet(path: &Path, batch: &RecordBatch) {
    let properties = WriterProperties::builder()
        .set_compression(Compression::BROTLI(BrotliLevel::default()))
        .build();
    let file = File::create(path).unwrap();
    let mut writer = ArrowWriter::try_new(file, batch.schema(), Some(properties)).unwrap();
    writer.write(batch).unwrap();
    writer.close().unwrap();
}

fn text(values: &[Option<&str>]) -> ArrayRef {
    Arc::new(StringArray::from(values.to_vec()))
}

fn integers(values: &[i64]) -> ArrayRef {
    Arc::new(Int64Array::from(values.to_vec()))
}

/// One row of the annotation table.
#[derive(Clone)]
pub struct Body {
    pub id: i64,
    pub kind: Option<&'static str>,
    pub superclass: Option<&'static str>,
    pub class: Option<&'static str>,
    pub soma_side: Option<&'static str>,
    pub root_side: Option<&'static str>,
    pub status: Option<&'static str>,
}

const fn body(
    id: i64,
    kind: Option<&'static str>,
    superclass: Option<&'static str>,
    class: Option<&'static str>,
    soma_side: Option<&'static str>,
    root_side: Option<&'static str>,
    status: Option<&'static str>,
) -> Body {
    Body {
        id,
        kind,
        superclass,
        class,
        soma_side,
        root_side,
        status,
    }
}

/// Nine bodies, deliberately out of order. Under the `superclass` rule seven are
/// kept, and sorted by identifier they are rows 0 to 6:
///
/// | Row | Id | Type | Superclass | Side | Role |
/// |---|---|---|---|---|---|
/// | 0 | 10 | DNa02 | descending_neuron | L (soma) | descending |
/// | 1 | 20 | DNa02 | descending_neuron | R (soma) | descending |
/// | 2 | 40 | LB3c | cb_sensory | L (root) | sensory |
/// | 3 | 50 | LB3c | cb_sensory | L (root) | sensory |
/// | 4 | 60 | none | vnc_sensory | U | sensory |
/// | 5 | 70 | KC | cb_intrinsic | M | none |
/// | 6 | 80 | MN9 | cb_motor | R | motor |
///
/// Body 30 has nothing (a fragment). Body 90 has a type and is traced but has no
/// superclass, so only the `typed` and `traced` rules keep it.
pub fn bodies() -> Vec<Body> {
    let traced = Some("Traced");
    vec![
        body(
            50,
            Some("LB3c"),
            Some("cb_sensory"),
            Some("gustatory"),
            None,
            Some("L"),
            traced,
        ),
        body(
            10,
            Some("DNa02"),
            Some("descending_neuron"),
            None,
            Some("L"),
            None,
            traced,
        ),
        body(
            20,
            Some("DNa02"),
            Some("descending_neuron"),
            None,
            Some("R"),
            None,
            traced,
        ),
        body(30, None, None, None, None, None, None),
        body(
            40,
            Some("LB3c"),
            Some("cb_sensory"),
            Some("chemosensory"),
            None,
            Some("L"),
            traced,
        ),
        body(
            60,
            None,
            Some("vnc_sensory"),
            None,
            None,
            Some("unknown"),
            Some("Orphan"),
        ),
        body(
            70,
            Some("KC"),
            Some("cb_intrinsic"),
            Some("Kenyon_Cell"),
            Some("M"),
            None,
            traced,
        ),
        body(
            80,
            Some("MN9"),
            Some("cb_motor"),
            None,
            Some("R"),
            None,
            traced,
        ),
        body(90, Some("X"), None, None, Some("L"), None, traced),
    ]
}

/// The annotation table for some bodies, with the column types of the real file:
/// plain text, one dictionary-coded text column and one numeric column.
pub fn annotations(bodies: &[Body]) -> RecordBatch {
    let column = |pick: fn(&Body) -> Option<&'static str>| -> ArrayRef {
        text(&bodies.iter().map(pick).collect::<Vec<_>>())
    };
    let label: DictionaryArray<Int8Type> = bodies.iter().map(|body| body.status).collect();
    let group: Float64Array = bodies.iter().map(|body| Some(body.id as f64)).collect();
    RecordBatch::try_from_iter([
        ("group", Arc::new(group) as ArrayRef),
        (
            "bodyId",
            integers(&bodies.iter().map(|body| body.id).collect::<Vec<_>>()),
        ),
        ("type", column(|body| body.kind)),
        ("superclass", column(|body| body.superclass)),
        ("class", column(|body| body.class)),
        ("somaSide", column(|body| body.soma_side)),
        ("rootSide", column(|body| body.root_side)),
        ("status", column(|body| body.status)),
        ("statusLabel", Arc::new(label) as ArrayRef),
    ])
    .unwrap()
}

/// Transmitter rows: body and consensus transmitter. Body 60 has a row with no
/// value, body 80 has no row, and body 999 is not in the annotations.
pub fn transmitters() -> Vec<(i64, Option<&'static str>)> {
    vec![
        (10, Some("acetylcholine")),
        (20, Some("gaba")),
        (30, Some("glutamate")),
        (40, Some("histamine")),
        (50, Some("unclear")),
        (60, None),
        (70, Some("dopamine")),
        (90, Some("serotonin")),
        (999, Some("acetylcholine")),
    ]
}

pub fn transmitter_table(rows: &[(i64, Option<&str>)]) -> RecordBatch {
    RecordBatch::try_from_iter([
        (
            "body",
            integers(&rows.iter().map(|row| row.0).collect::<Vec<_>>()),
        ),
        (
            "consensus_nt",
            text(&rows.iter().map(|row| row.1).collect::<Vec<_>>()),
        ),
    ])
    .unwrap()
}

/// Twelve connections as (source body, target body, contacts), out of order:
/// 341 contacts in all. Two touch a body that is never kept (30 and 999), two are
/// self-connections, two have a single contact.
pub fn weights() -> Vec<(i64, i64, i64)> {
    vec![
        (10, 20, 5),
        (20, 10, 3),
        (40, 10, 1),
        (50, 10, 2),
        (10, 10, 4),
        (70, 80, 7),
        (10, 30, 9),
        (999, 10, 2),
        (60, 70, 1),
        (10, 80, 300),
        (20, 80, 6),
        (80, 80, 1),
    ]
}

pub fn weight_table(rows: &[(i64, i64, i64)]) -> RecordBatch {
    RecordBatch::try_from_iter([
        (
            "body_pre",
            integers(&rows.iter().map(|row| row.0).collect::<Vec<_>>()),
        ),
        (
            "body_post",
            integers(&rows.iter().map(|row| row.1).collect::<Vec<_>>()),
        ),
        (
            "weight",
            integers(&rows.iter().map(|row| row.2).collect::<Vec<_>>()),
        ),
    ])
    .unwrap()
}

/// Writes a MaleCNS-shaped source set into `directory`. The weights go out as two
/// record batches so that reading across batches is exercised.
pub fn write_malecns(
    directory: &Path,
    bodies: &[Body],
    transmitters: &[(i64, Option<&str>)],
    weights: &[(i64, i64, i64)],
) -> MaleCnsSources {
    let sources = MaleCnsSources {
        weights: directory.join("weights.feather"),
        annotations: directory.join("annotations.feather"),
        transmitters: directory.join("transmitters.feather"),
    };
    write_feather(&sources.annotations, &[annotations(bodies)]);
    write_feather(&sources.transmitters, &[transmitter_table(transmitters)]);
    let (first, second) = weights.split_at(weights.len() / 2);
    write_feather(
        &sources.weights,
        &[weight_table(first), weight_table(second)],
    );
    sources
}

/// The standard MaleCNS-shaped source set.
pub fn standard_malecns(directory: &Path) -> MaleCnsSources {
    write_malecns(directory, &bodies(), &transmitters(), &weights())
}

/// One row of the FlyWire connectivity table: source index, target index, contact
/// count and sign, with the neuron identifiers filled in from the neuron list.
pub struct Connection {
    pub pre: i64,
    pub post: i64,
    pub contacts: i64,
    pub sign: i64,
}

/// Writes a FlyWire-shaped source set: the neuron list as CSV and the connections
/// as Parquet. `ids[i]` is the neuron at index `i`.
pub fn write_flywire(directory: &Path, ids: &[i64], connections: &[Connection]) -> FlyWireSources {
    let sources = FlyWireSources {
        neurons: directory.join("completeness.csv"),
        connectivity: directory.join("connectivity.parquet"),
    };
    let mut list = String::from(",Completed\n");
    for id in ids {
        list.push_str(&format!("{id},True\n"));
    }
    std::fs::write(&sources.neurons, list).unwrap();
    write_parquet(&sources.connectivity, &connectivity(ids, connections));
    sources
}

pub fn connectivity(ids: &[i64], connections: &[Connection]) -> RecordBatch {
    let column = |pick: &dyn Fn(&Connection) -> i64| -> ArrayRef {
        integers(&connections.iter().map(pick).collect::<Vec<_>>())
    };
    RecordBatch::try_from_iter([
        ("Presynaptic_ID", column(&|c| ids[c.pre as usize])),
        ("Postsynaptic_ID", column(&|c| ids[c.post as usize])),
        ("Presynaptic_Index", column(&|c| c.pre)),
        ("Postsynaptic_Index", column(&|c| c.post)),
        ("Connectivity", column(&|c| c.contacts)),
        ("Excitatory", column(&|c| c.sign)),
        (
            "Excitatory x Connectivity",
            column(&|c| c.sign * c.contacts),
        ),
    ])
    .unwrap()
}

/// A path inside a directory, for output files.
pub fn output(directory: &Path, name: &str) -> PathBuf {
    directory.join(name)
}
pub mod network;

/// A graph file for harness tests: the hand-made MaleCNS-shaped tables with
/// stronger weights, so that the two taste neurons (LB3c) drive the left
/// descending neuron (DNa02) hard, and that drives the motor neuron (MN9) hard.
pub fn harness_graph_file(directory: &Path) -> GraphFile {
    let mut weights = weights();
    for row in &mut weights {
        if (row.0 == 40 || row.0 == 50) && row.1 == 10 {
            row.2 = 400;
        }
    }
    let sources = write_malecns(directory, &bodies(), &transmitters(), &weights);
    let output = directory.join("out.graph");
    let policy = GraphPolicy::malecns(SignPolicy::shiu());
    build_malecns("test-v1", &sources, &policy, &output).unwrap();
    GraphFile::open(&output).unwrap()
}

/// A small harness for that graph file: sugar and image motion in; proboscis,
/// turn, a jump event and a plain rate out.
pub const HARNESS: &str = r#"{
  "format": 1,
  "name": "test",
  "dataset": "test-v1",
  "channels": 1,
  "senses": [
    {"channel": "taste_labellum", "element": "sugar",
     "target": {"where": {"type": ["LB3c"]}, "count": 2},
     "input": "rate", "gain": 400.0, "provenance": "literature", "source": "a test"},
    {"channel": "flow_yaw", "element": "left",
     "target": {"unit": "DNa02@L"}, "input": "current", "gain": 2.0, "offset": 7.0,
     "provenance": "hand_set"},
    {"channel": "flow_yaw", "element": "right",
     "target": {"unit": "DNa02@R"}, "input": "current", "gain": 2.0, "offset": 7.0,
     "provenance": "hand_set"}
  ],
  "actions": [
    {"channel": "proboscis_extend",
     "decoder": {"level": {"terms": [{"target": {"where": {"type": ["MN9"]}, "count": 1}, "full_scale": 100.0}], "tau": 60.0}},
     "provenance": "literature"},
    {"channel": "walk_turn",
     "decoder": {"difference": {"terms": [{"left": {"unit": "DNa02@L"}, "right": {"unit": "DNa02@R"}}], "full_scale": 50.0, "tau": 60.0}},
     "provenance": "literature"},
    {"channel": "jump",
     "decoder": {"event": {"target": {"unit": "MN9@R"}, "spikes": 4, "window": 50.0, "refractory": 300.0}},
     "provenance": "hand_set"},
    {"channel": "groom", "element": "antenna",
     "decoder": {"rate": {"target": {"where": {"type": ["DNa02"]}}, "tau": 60.0}},
     "provenance": "hand_set"}
  ]
}"#;

/// A harness for the same graph file with what a fly in a world needs: sugar at
/// the proboscis drives the motor neuron that extends it and pumps, and image
/// motion on one eye drives that side's turning neuron.
pub const WORLD_HARNESS: &str = r#"{
  "format": 1,
  "name": "world-test",
  "dataset": "test-v1",
  "channels": 2,
  "senses": [
    {"channel": "taste_labellum", "element": "sugar",
     "target": {"where": {"type": ["LB3c"]}, "count": 2},
     "input": "rate", "gain": 400.0, "provenance": "literature", "source": "a test"},
    {"channel": "flow_yaw", "element": "left",
     "target": {"unit": "DNa02@L"}, "input": "current", "gain": 10.0, "offset": 7.0,
     "provenance": "hand_set"},
    {"channel": "flow_yaw", "element": "right",
     "target": {"unit": "DNa02@R"}, "input": "current", "gain": 10.0, "offset": 7.0,
     "provenance": "hand_set"}
  ],
  "actions": [
    {"channel": "proboscis_extend",
     "decoder": {"level": {"terms": [{"target": {"where": {"type": ["MN9"]}, "count": 1}, "full_scale": 100.0}], "tau": 60.0}},
     "provenance": "literature"},
    {"channel": "ingest",
     "decoder": {"level": {"terms": [{"target": {"where": {"type": ["MN9"]}, "count": 1}, "full_scale": 100.0}], "tau": 60.0}},
     "provenance": "literature"},
    {"channel": "walk_turn",
     "decoder": {"difference": {"terms": [{"left": {"unit": "DNa02@L"}, "right": {"unit": "DNa02@R"}}], "full_scale": 50.0, "tau": 60.0}},
     "provenance": "literature"}
  ]
}"#;
