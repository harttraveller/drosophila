//! Builds a graph file from the MaleCNS flat connectome tables.
//!
//! Three sources: the body annotations (one row per body), the transmitter
//! predictions (one row per body) and the connection weights (one row per ordered
//! pair of bodies, with the number of synaptic contacts).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arrow_array::{
    Array, ArrayRef, BooleanArray, Int8Array, RecordBatch, StringArray, UInt32Array,
};
use arrow_cast::cast;
use arrow_schema::{DataType, Field, Schema};
use arrow_select::filter::filter_record_batch;
use arrow_select::take::take_record_batch;

use super::edges::{EdgeCollector, EdgeError};
use super::error::DataError;
use super::file::{self, Parts};
use super::manifest::{
    self, Manifest, NeuronAccount, RemovedEdges, RemovedNeurons, SignGroup, Tally,
};
use super::policy::{Effect, GraphPolicy, NeuronRule, SignRule, Transmitter};
use super::sources::{self, IdLookup};
use super::table::Table;
use super::units;

/// The three MaleCNS source files.
#[derive(Debug, Clone)]
pub struct MaleCnsSources {
    /// `connectome-weights-*.feather`: `body_pre`, `body_post`, `weight`.
    pub weights: PathBuf,
    /// `body-annotations-*.feather`: `bodyId` and the annotation columns.
    pub annotations: PathBuf,
    /// `body-neurotransmitters-*.feather`: `body`, `consensus_nt` and others.
    pub transmitters: PathBuf,
}

/// Columns the build adds to the annotation table.
const ADDED: [&str; 5] = ["side", "role", "transmitter", "sign", "effect"];

/// Builds the graph file for a MaleCNS release and returns its manifest.
///
/// `dataset` names the release, for example `malecns-v1.0`. The neuron table is the
/// annotation table restricted to the kept neurons, in ascending `bodyId` order,
/// with five columns added: `side`, `role`, `transmitter`, `sign` and `effect`.
pub fn build_malecns(
    dataset: &str,
    sources: &MaleCnsSources,
    policy: &GraphPolicy,
    output: &Path,
) -> Result<Manifest, DataError> {
    policy.validate()?;
    let SignRule::Transmitter(sign_policy) = &policy.sign else {
        return Err(DataError::Policy(
            "MaleCNS edges carry no published sign; choose a transmitter sign policy".to_owned(),
        ));
    };
    let files = vec![
        sources::describe("weights", &sources.weights)?,
        sources::describe("annotations", &sources.annotations)?,
        sources::describe("transmitters", &sources.transmitters)?,
    ];

    let (annotations, neuron_account) = read_neurons(&sources.annotations, policy.neurons)?;
    let ids = sources::int64(&sources.annotations, &annotations, "bodyId")?;
    let lookup = IdLookup::new(ids).map_err(|row| {
        DataError::source(
            &sources.annotations,
            format!("bodyId {} appears more than once", ids[row]),
        )
    })?;
    let body_ids = ids
        .iter()
        .map(|&id| u64::try_from(id))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| DataError::source(&sources.annotations, "a bodyId is negative"))?;

    let transmitters = read_transmitters(&sources.transmitters, &lookup, ids)?;
    let kinds = sources::text(&sources.annotations, &annotations, "type")?;
    let mut overridden: BTreeMap<&str, u64> = sign_policy
        .by_type
        .keys()
        .map(|name| (name.as_str(), 0))
        .collect();
    let effects: Vec<Effect> = (0..ids.len())
        .map(|row| {
            let by_type = kinds
                .is_valid(row)
                .then(|| sign_policy.by_type.get_key_value(kinds.value(row)))
                .flatten();
            match by_type {
                Some((name, &effect)) => {
                    *overridden.entry(name.as_str()).or_default() += 1;
                    effect
                }
                None => sign_policy.effect(transmitters[row]),
            }
        })
        .collect();
    if let Some((name, _)) = overridden.iter().find(|&(_, &neurons)| neurons == 0) {
        return Err(DataError::Policy(format!(
            "the sign policy names cell type '{name}', which no kept neuron has"
        )));
    }

    // Edges: keep rows whose two ends are both kept neurons.
    let mut collector = EdgeCollector::new(ids.len());
    let mut source = Tally::default();
    let mut dropped = Tally::default();
    sources::for_each_feather_batch(
        &sources.weights,
        &["body_pre", "body_post", "weight"],
        |batch| {
            let pre = sources::int64(&sources.weights, batch, "body_pre")?;
            let post = sources::int64(&sources.weights, batch, "body_post")?;
            let weight = sources::int64(&sources.weights, batch, "weight")?;
            for ((&pre, &post), &weight) in pre.iter().zip(post).zip(weight) {
                let contacts = u32::try_from(weight)
                    .ok()
                    .filter(|&contacts| contacts > 0)
                    .ok_or_else(|| {
                        DataError::source(
                            &sources.weights,
                            format!("the pair {pre} -> {post} has a weight of {weight}"),
                        )
                    })?;
                source.add(contacts);
                match (lookup.get(pre), lookup.get(post)) {
                    (Some(pre), Some(post)) => collector.push(pre, post, contacts),
                    _ => dropped.add(contacts),
                }
            }
            Ok(())
        },
    )?;
    let edge_error = |error: EdgeError| edge_error(&sources.weights, &body_ids, &error);
    let raw = collector.finish().map_err(edge_error)?;
    let removed = vec![RemovedEdges {
        rule: "endpoint_not_kept".to_owned(),
        tally: dropped,
    }];
    let signed = raw
        .apply(policy, &effects, source, removed)
        .map_err(edge_error)?;
    drop(raw);

    // The neuron table: the kept annotation rows plus the build's own columns.
    let soma = sources::text(&sources.annotations, &annotations, "somaSide")?;
    let root = sources::text(&sources.annotations, &annotations, "rootSide")?;
    let superclass = sources::text(&sources.annotations, &annotations, "superclass")?;
    let side: StringArray = (0..ids.len())
        .map(|row| Some(units::side_of(option(soma, row), option(root, row))))
        .collect();
    let role: StringArray = (0..ids.len())
        .map(|row| option(superclass, row).and_then(units::role_of))
        .collect();
    let transmitter: StringArray = transmitters
        .iter()
        .map(|transmitter| Some(transmitter.name()))
        .collect();
    let signs: Int8Array = effects.iter().map(|effect| Some(effect.sign())).collect();
    let effect_names: StringArray = effects.iter().map(|effect| Some(effect.name())).collect();
    let added: [ArrayRef; 5] = [
        Arc::new(side),
        Arc::new(role),
        Arc::new(transmitter),
        Arc::new(signs),
        Arc::new(effect_names),
    ];
    let schema = annotations.schema();
    let mut fields: Vec<Field> = schema.fields().iter().map(|f| f.as_ref().clone()).collect();
    let mut columns = annotations.columns().to_vec();
    for (name, column) in ADDED.into_iter().zip(added) {
        if schema.index_of(name).is_ok() {
            return Err(DataError::source(
                &sources.annotations,
                format!("it already has a column '{name}', which the build adds"),
            ));
        }
        fields.push(Field::new(name, column.data_type().clone(), true));
        columns.push(column);
    }
    let neurons = RecordBatch::try_new(Arc::new(Schema::new(fields)), columns)
        .map_err(|error| DataError::arrow(&sources.annotations, &error))?;
    let neurons = Table::new(neurons);
    let (unit_table, roles) = units::build(&neurons)?;

    let mut groups: BTreeMap<(usize, Effect), (u64, Tally)> = BTreeMap::new();
    for (row, &transmitter) in transmitters.iter().enumerate() {
        let order = Transmitter::ALL
            .iter()
            .position(|&other| other == transmitter)
            .expect("every transmitter is listed");
        let (count, tally) = groups.entry((order, effects[row])).or_default();
        *count += 1;
        tally.edges += signed.outgoing[row].edges;
        tally.contacts += signed.outgoing[row].contacts;
    }
    let sign_groups = groups
        .into_iter()
        .map(|((order, effect), (neurons, outgoing))| SignGroup {
            label: Transmitter::ALL[order].name().to_owned(),
            sign: effect.sign(),
            effect: effect.name().to_owned(),
            neurons,
            outgoing,
        })
        .collect();

    let manifest = Manifest {
        format_version: super::container::FORMAT_VERSION,
        dataset: dataset.to_owned(),
        builder: manifest::builder(),
        identity: manifest::identity(dataset, &files, policy),
        sources: files,
        policy: policy.clone(),
        neurons: neuron_account,
        edges: signed.account,
        sign_groups,
        roles,
    };
    file::write(
        output,
        &Parts {
            graph: &signed.graph,
            modulatory: &signed.modulatory,
            body_ids: &body_ids,
            neurons: &neurons,
            units: &unit_table,
            manifest: &manifest,
        },
    )?;
    Ok(manifest)
}

/// Reads the annotation table and keeps the rows the rule selects, in ascending
/// `bodyId` order. Text stored with a dictionary is expanded to plain text, and the
/// table's own metadata (a description of a pandas index) is left behind.
fn read_neurons(path: &Path, rule: NeuronRule) -> Result<(RecordBatch, NeuronAccount), DataError> {
    let arrow = |error| DataError::arrow(path, &error);
    let table = sources::read_feather(path)?;

    let mut fields = Vec::with_capacity(table.num_columns());
    let mut columns = Vec::with_capacity(table.num_columns());
    for (field, column) in table.schema().fields().iter().zip(table.columns()) {
        let expand = match field.data_type() {
            DataType::LargeUtf8 => true,
            DataType::Dictionary(_, value) => {
                matches!(value.as_ref(), DataType::Utf8 | DataType::LargeUtf8)
            }
            _ => false,
        };
        if expand {
            fields.push(Field::new(
                field.name(),
                DataType::Utf8,
                field.is_nullable(),
            ));
            columns.push(cast(column, &DataType::Utf8).map_err(arrow)?);
        } else {
            fields.push(field.as_ref().clone());
            columns.push(Arc::clone(column));
        }
    }
    let table = RecordBatch::try_new(Arc::new(Schema::new(fields)), columns).map_err(arrow)?;

    let (rule_name, keep): (&str, BooleanArray) = match rule {
        NeuronRule::Superclass => {
            let column = sources::text(path, &table, "superclass")?;
            (
                "no_superclass",
                (0..table.num_rows())
                    .map(|row| Some(column.is_valid(row)))
                    .collect(),
            )
        }
        NeuronRule::Typed => {
            let column = sources::text(path, &table, "type")?;
            (
                "no_type",
                (0..table.num_rows())
                    .map(|row| Some(column.is_valid(row)))
                    .collect(),
            )
        }
        NeuronRule::Traced => {
            let column = sources::text(path, &table, "status")?;
            (
                "status_not_traced",
                column
                    .iter()
                    .map(|value| Some(value == Some("Traced")))
                    .collect(),
            )
        }
        NeuronRule::Listed => {
            return Err(DataError::Policy(
                "the 'listed' neuron rule is for FlyWire; MaleCNS needs 'superclass', \
                 'traced' or 'typed'"
                    .to_owned(),
            ));
        }
    };
    let kept = filter_record_batch(&table, &keep).map_err(arrow)?;
    let account = NeuronAccount {
        source_rows: table.num_rows() as u64,
        removed: vec![RemovedNeurons {
            rule: rule_name.to_owned(),
            neurons: (table.num_rows() - kept.num_rows()) as u64,
        }],
        kept: kept.num_rows() as u64,
    };

    let ids = sources::int64(path, &kept, "bodyId")?;
    if ids.windows(2).all(|pair| pair[0] < pair[1]) {
        return Ok((kept, account));
    }
    let mut order: Vec<u32> = (0..ids.len() as u32).collect();
    order.sort_unstable_by_key(|&row| ids[row as usize]);
    let sorted = take_record_batch(&kept, &UInt32Array::from(order)).map_err(arrow)?;
    Ok((sorted, account))
}

/// The consensus transmitter of each kept neuron; `Absent` for neurons the table
/// does not list or lists without a value.
fn read_transmitters(
    path: &Path,
    lookup: &IdLookup,
    ids: &[i64],
) -> Result<Vec<Transmitter>, DataError> {
    let mut transmitters = vec![Transmitter::Absent; ids.len()];
    let mut seen = vec![false; ids.len()];
    sources::for_each_feather_batch(path, &["body", "consensus_nt"], |batch| {
        let bodies = sources::int64(path, batch, "body")?;
        let names = sources::text(path, batch, "consensus_nt")?;
        for (row, &body) in bodies.iter().enumerate() {
            // Every value is checked, kept neuron or not: a name this code does not
            // know means the table is not the one it was written for.
            let transmitter = match names.is_valid(row).then(|| names.value(row)) {
                None => Transmitter::Absent,
                Some(name) => Transmitter::parse(name).ok_or_else(|| {
                    DataError::source(
                        path,
                        format!("body {body} has the unknown transmitter '{name}'"),
                    )
                })?,
            };
            let Some(neuron) = lookup.get(body) else {
                continue;
            };
            let neuron = neuron as usize;
            if std::mem::replace(&mut seen[neuron], true) {
                return Err(DataError::source(
                    path,
                    format!("body {body} appears more than once"),
                ));
            }
            transmitters[neuron] = transmitter;
        }
        Ok(())
    })?;
    Ok(transmitters)
}

/// The value of a text column at a row, or `None` where it is missing.
fn option(column: &StringArray, row: usize) -> Option<&str> {
    column.is_valid(row).then(|| column.value(row))
}

/// Describes an edge problem with the dataset's own neuron identifiers.
pub(crate) fn edge_error(path: &Path, body_ids: &[u64], error: &EdgeError) -> DataError {
    let id = |neuron: u32| body_ids[neuron as usize];
    let message = match *error {
        EdgeError::Duplicate { source, target } => format!(
            "the pair {} -> {} appears more than once",
            id(source),
            id(target)
        ),
        EdgeError::TooMany => "more edges than a 32-bit offset can address".to_owned(),
        EdgeError::CountTooLarge {
            source,
            target,
            contacts,
        } => format!(
            "the pair {} -> {} has {contacts} contacts; the graph file holds at most {}",
            id(source),
            id(target),
            i16::MAX
        ),
    };
    DataError::source(path, message)
}
