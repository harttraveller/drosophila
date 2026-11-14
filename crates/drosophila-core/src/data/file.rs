//! A graph file: the graph, the neurons it is made of, the units defined on them
//! and the manifest of the build, in one container.
//!
//! Sections, in file order:
//!
//! | Tag | Contents |
//! |---|---|
//! | `row_ptr` | `u32[N + 1]`: offsets into the two edge arrays |
//! | `targets` | `u32[E]`: the target neuron of each edge |
//! | `counts` | `i16[E]`: the signed contact count of each edge |
//! | `body_ids` | `u64[N]`: the dataset's identifier of each neuron, ascending |
//! | `neurons` | Arrow IPC stream: one row per neuron, in the same order |
//! | `units` | Arrow IPC stream: one row per unit |
//! | `manifest` | JSON: sources, policy and what each rule removed |
//!
//! The container layout is described in [`super::container`].

use std::fs;
use std::path::Path;
use std::sync::Arc;

use arrow_array::{Array, Int64Array};

use crate::kernel::Graph;

use super::container::{self, Container, Hash, Section};
use super::edges::balanced;
use super::error::DataError;
use super::manifest::Manifest;
use super::table::Table;
use super::units;

const ROW_PTR: &str = "row_ptr";
const TARGETS: &str = "targets";
const COUNTS: &str = "counts";
const BODY_IDS: &str = "body_ids";
const NEURONS: &str = "neurons";
const UNITS: &str = "units";
const MANIFEST: &str = "manifest";

/// What a builder hands over to be written.
pub(crate) struct Parts<'a> {
    pub(crate) graph: &'a Graph,
    pub(crate) body_ids: &'a [u64],
    pub(crate) neurons: &'a Table,
    pub(crate) units: &'a Table,
    pub(crate) manifest: &'a Manifest,
}

fn little_endian<const WIDTH: usize, T: Copy>(
    values: &[T],
    encode: impl Fn(T) -> [u8; WIDTH],
) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * WIDTH);
    for &value in values {
        bytes.extend_from_slice(&encode(value));
    }
    bytes
}

fn decode<const WIDTH: usize, T>(bytes: &[u8], decode: impl Fn([u8; WIDTH]) -> T) -> Vec<T> {
    bytes
        .chunks_exact(WIDTH)
        .map(|chunk| decode(chunk.try_into().expect("chunks have the requested width")))
        .collect()
}

/// Writes a graph file. The bytes depend only on `parts`.
///
/// The file is written beside its destination and moved into place when complete,
/// so a failed build never leaves a partial file under the final name.
pub(crate) fn write(path: &Path, parts: &Parts<'_>) -> Result<(), DataError> {
    let row_ptr = little_endian(parts.graph.row_ptr(), u32::to_le_bytes);
    let targets = little_endian(parts.graph.targets(), u32::to_le_bytes);
    let counts = little_endian(parts.graph.counts(), i16::to_le_bytes);
    let body_ids = little_endian(parts.body_ids, u64::to_le_bytes);
    let neurons = parts.neurons.to_ipc();
    let units = parts.units.to_ipc();
    let manifest = parts.manifest.to_json().into_bytes();
    let sections = [
        (ROW_PTR, &row_ptr),
        (TARGETS, &targets),
        (COUNTS, &counts),
        (BODY_IDS, &body_ids),
        (NEURONS, &neurons),
        (UNITS, &units),
        (MANIFEST, &manifest),
    ]
    .map(|(tag, bytes)| Section { tag, bytes });
    let bytes = container::encode(
        parts.graph.neuron_count() as u64,
        parts.graph.edge_count() as u64,
        &sections,
    );

    let mut partial = path.as_os_str().to_owned();
    partial.push(".part");
    let partial = Path::new(&partial);
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|error| DataError::io(parent, error))?;
    }
    fs::write(partial, bytes)
        .and_then(|()| fs::rename(partial, path))
        .map_err(|error| {
            // Best effort: the write already failed, so a leftover is all that is at stake.
            let _ = fs::remove_file(partial);
            DataError::io(path, error)
        })
}

/// A graph file loaded into memory with every check passed.
#[derive(Debug)]
pub struct GraphFile {
    id: Hash,
    graph: Arc<Graph>,
    body_ids: Vec<u64>,
    neurons: Table,
    units: Table,
    manifest: Manifest,
}

impl GraphFile {
    /// Reads and verifies a graph file.
    ///
    /// The file is refused unless all of this holds: the container is intact (see
    /// [`Container::decode`]); the arrays have the lengths the header promises and
    /// form a valid graph; neuron identifiers ascend; the neuron table has one row
    /// per neuron with the same identifiers; every unit's selector matches the number
    /// of neurons recorded for it; and the manifest's totals equal the graph's.
    pub fn open(path: &Path) -> Result<Self, DataError> {
        let bytes = fs::read(path).map_err(|error| DataError::io(path, error))?;
        Self::from_bytes(path, bytes)
    }

    /// As [`GraphFile::open`], for a file already in memory. `path` is only used in
    /// error messages.
    pub fn from_bytes(path: &Path, bytes: Vec<u8>) -> Result<Self, DataError> {
        let corrupt = |message: String| DataError::corrupt(path, message);
        let container = Container::decode(path, bytes)?;
        let neuron_count = usize::try_from(container.neuron_count())
            .map_err(|_| corrupt("the neuron count does not fit this platform".to_owned()))?;
        let edge_count = usize::try_from(container.edge_count())
            .map_err(|_| corrupt("the edge count does not fit this platform".to_owned()))?;

        let array = |tag: &str, items: usize, width: usize| -> Result<&[u8], DataError> {
            let section = container
                .section(tag)
                .ok_or_else(|| corrupt(format!("it has no '{tag}' section")))?;
            if items.checked_mul(width) != Some(section.len()) {
                return Err(corrupt(format!(
                    "section '{tag}' has {} bytes, expected {items} values of {width} bytes",
                    section.len()
                )));
            }
            Ok(section)
        };
        let table = |tag: &str| -> Result<Table, DataError> {
            let section = container
                .section(tag)
                .ok_or_else(|| corrupt(format!("it has no '{tag}' section")))?;
            Table::from_ipc(path, tag, section)
        };

        let rows = neuron_count
            .checked_add(1)
            .ok_or_else(|| corrupt("the neuron count is too large".to_owned()))?;
        let graph = Graph::from_parts(
            decode(array(ROW_PTR, rows, 4)?, u32::from_le_bytes),
            decode(array(TARGETS, edge_count, 4)?, u32::from_le_bytes),
            decode(array(COUNTS, edge_count, 2)?, i16::from_le_bytes),
        )
        .map_err(|error| corrupt(error.to_string()))?;
        let body_ids = decode(array(BODY_IDS, neuron_count, 8)?, u64::from_le_bytes);
        if body_ids.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(corrupt("neuron identifiers are not ascending".to_owned()));
        }

        let neurons = table(NEURONS)?;
        let table_ids = neurons
            .batch()
            .column_by_name("bodyId")
            .and_then(|column| column.as_any().downcast_ref::<Int64Array>())
            .filter(|column| column.null_count() == 0)
            .ok_or_else(|| {
                corrupt("the neuron table has no complete 'bodyId' column".to_owned())
            })?;
        let same_ids = table_ids.len() == body_ids.len()
            && table_ids
                .values()
                .iter()
                .zip(&body_ids)
                .all(|(&table_id, &id)| u64::try_from(table_id) == Ok(id));
        if !same_ids {
            return Err(corrupt(
                "the neuron table does not list the graph's neurons in order".to_owned(),
            ));
        }

        let units = table(UNITS)?;
        units::enforce(&units, &neurons).map_err(|error| corrupt(error.to_string()))?;

        let manifest = container
            .section(MANIFEST)
            .ok_or_else(|| corrupt("it has no 'manifest' section".to_owned()))?;
        let manifest: Manifest = serde_json::from_slice(manifest)
            .map_err(|error| corrupt(format!("the manifest: {error}")))?;
        let totals_agree = manifest.neurons.kept == neuron_count as u64
            && manifest.edges.kept.edges == edge_count as u64
            && manifest.edges.kept.contacts == graph.contact_count()
            && balanced(&manifest.edges);
        if !totals_agree {
            return Err(corrupt(
                "the manifest's totals do not match the graph".to_owned(),
            ));
        }

        Ok(Self {
            id: *container.id(),
            graph: Arc::new(graph),
            body_ids,
            neurons,
            units,
            manifest,
        })
    }

    /// The file's content hash as 64 hexadecimal digits. It covers every byte.
    pub fn id(&self) -> String {
        container::hex(&self.id)
    }

    /// The graph. Cloning the `Arc` shares it; the graph itself is never copied.
    pub fn graph(&self) -> &Arc<Graph> {
        &self.graph
    }

    /// The dataset's identifier of each neuron, ascending. Row `i` of the graph and
    /// of the neuron table is the neuron `body_ids()[i]`.
    pub fn body_ids(&self) -> &[u64] {
        &self.body_ids
    }

    /// One row per neuron: the dataset's annotations and the build's additions.
    pub fn neurons(&self) -> &Table {
        &self.neurons
    }

    /// One row per unit.
    pub fn units(&self) -> &Table {
        &self.units
    }

    /// The record of the build.
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
}
