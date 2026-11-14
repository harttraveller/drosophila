//! Builds a graph file from the FlyWire tables in the form Shiu et al. published
//! them, for validating the kernel against their results.
//!
//! Two sources: a neuron list (a CSV whose row order defines their neuron index)
//! and a connectivity table (Parquet) with one row per ordered pair, giving the
//! contact count and a sign that is the same for every edge leaving a neuron.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arrow_array::{ArrayRef, BooleanArray, Int8Array, Int64Array, RecordBatch, StringArray};

use super::edges::EdgeCollector;
use super::error::DataError;
use super::file::{self, Parts};
use super::malecns::edge_error;
use super::manifest::{self, Manifest, NeuronAccount, SignGroup, Tally};
use super::policy::{Effect, GraphPolicy, NeuronRule, SignRule};
use super::sources;
use super::table::Table;
use super::units;

/// The two FlyWire source files of one release.
#[derive(Debug, Clone)]
pub struct FlyWireSources {
    /// `Completeness_*.csv`: one neuron per row, identifier then `Completed`.
    pub neurons: PathBuf,
    /// `Connectivity_*.parquet`: one row per connected pair.
    pub connectivity: PathBuf,
}

const COLUMNS: [&str; 7] = [
    "Presynaptic_ID",
    "Postsynaptic_ID",
    "Presynaptic_Index",
    "Postsynaptic_Index",
    "Connectivity",
    "Excitatory",
    "Excitatory x Connectivity",
];

/// Builds the graph file for a FlyWire release and returns its manifest.
///
/// `dataset` names the release, for example `flywire-v783`. Neurons are stored in
/// ascending identifier order, which for the published files is also the order of
/// the neuron list, so row `i` here is index `i` in Shiu's code. The neuron table
/// has `bodyId`, `Completed`, `sign` (`0` for a neuron with no outgoing edge) and
/// `effect`. There are no modulatory edges.
pub fn build_flywire(
    dataset: &str,
    sources: &FlyWireSources,
    policy: &GraphPolicy,
    output: &Path,
) -> Result<Manifest, DataError> {
    policy.validate()?;
    if policy.neurons != NeuronRule::Listed || policy.sign != SignRule::Published {
        return Err(DataError::Policy(
            "FlyWire is built from its published neuron list and edge signs; use the \
             'listed' neuron rule and the 'published' sign rule"
                .to_owned(),
        ));
    }
    let files = vec![
        sources::describe("neurons", &sources.neurons)?,
        sources::describe("connectivity", &sources.connectivity)?,
    ];

    // `listed[i]` is the neuron at index `i` in the published files.
    let listed = read_neuron_list(&sources.neurons)?;
    let mut order: Vec<u32> = (0..listed.len() as u32).collect();
    order.sort_unstable_by_key(|&index| listed[index as usize].0);
    if let Some(pair) = order
        .windows(2)
        .find(|pair| listed[pair[0] as usize].0 == listed[pair[1] as usize].0)
    {
        return Err(DataError::source(
            &sources.neurons,
            format!(
                "neuron {} appears more than once",
                listed[pair[0] as usize].0
            ),
        ));
    }
    // `row_of[i]` is where published index `i` lands once sorted by identifier.
    let mut row_of = vec![0u32; listed.len()];
    for (row, &index) in order.iter().enumerate() {
        row_of[index as usize] = row as u32;
    }
    let body_ids: Vec<u64> = order.iter().map(|&i| listed[i as usize].0).collect();

    let path = &sources.connectivity;
    let mut collector = EdgeCollector::new(listed.len());
    let mut source = Tally::default();
    let mut signs = vec![0i8; listed.len()];
    sources::for_each_parquet_batch(path, &COLUMNS, |batch| {
        let [
            pre_id,
            post_id,
            pre_index,
            post_index,
            contacts,
            sign,
            signed,
        ] = COLUMNS.map(|name| sources::int64(path, batch, name));
        let (pre_id, post_id, pre_index, post_index) = (pre_id?, post_id?, pre_index?, post_index?);
        let (contacts, sign, signed) = (contacts?, sign?, signed?);
        for row in 0..batch.num_rows() {
            let fail = |message: String| {
                DataError::source(
                    path,
                    format!("the pair {} -> {}: {message}", pre_id[row], post_id[row]),
                )
            };
            let resolve = |index: i64, id: i64| {
                usize::try_from(index)
                    .ok()
                    .filter(|&index| {
                        listed.get(index).map(|neuron| neuron.0) == u64::try_from(id).ok()
                    })
                    .ok_or_else(|| {
                        fail(format!(
                            "index {index} is not neuron {id} in the neuron list"
                        ))
                    })
            };
            let pre = resolve(pre_index[row], pre_id[row])?;
            let post = resolve(post_index[row], post_id[row])?;
            let count = u32::try_from(contacts[row])
                .ok()
                .filter(|&count| count > 0)
                .ok_or_else(|| fail(format!("a contact count of {}", contacts[row])))?;
            let edge_sign: i8 = match sign[row] {
                1 => 1,
                -1 => -1,
                other => return Err(fail(format!("a sign of {other}"))),
            };
            if signed[row] != i64::from(edge_sign) * contacts[row] {
                return Err(fail(format!(
                    "signed count {} is not sign times count",
                    signed[row]
                )));
            }
            let neuron = row_of[pre] as usize;
            if signs[neuron] == 0 {
                signs[neuron] = edge_sign;
            } else if signs[neuron] != edge_sign {
                return Err(fail(
                    "its source neuron has outgoing edges of both signs".to_owned(),
                ));
            }
            source.add(count);
            collector.push(row_of[pre], row_of[post], count);
        }
        Ok(())
    })?;
    let edge_error = |error| edge_error(path, &body_ids, &error);
    let raw = collector.finish().map_err(edge_error)?;
    let effects: Vec<Effect> = signs.iter().map(|&sign| Effect::of_sign(sign)).collect();
    let signed = raw
        .apply(policy, &effects, source, Vec::new())
        .map_err(edge_error)?;
    drop(raw);

    let ids = body_ids
        .iter()
        .map(|&id| i64::try_from(id))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| DataError::source(&sources.neurons, "an identifier exceeds 63 bits"))?;
    let completed: BooleanArray = order
        .iter()
        .map(|&index| Some(listed[index as usize].1))
        .collect();
    let effect_names: StringArray = effects.iter().map(|effect| Some(effect.name())).collect();
    let columns: [(&str, ArrayRef); 4] = [
        ("bodyId", Arc::new(Int64Array::from(ids))),
        ("Completed", Arc::new(completed)),
        ("sign", Arc::new(Int8Array::from(signs.clone()))),
        ("effect", Arc::new(effect_names)),
    ];
    let neurons =
        Table::new(RecordBatch::try_from_iter(columns).expect("neuron columns have equal lengths"));
    let (unit_table, roles) = units::build(&neurons)?;

    let sign_groups = [("inhibitory", -1), ("no_outputs", 0), ("excitatory", 1)]
        .into_iter()
        .map(|(label, sign)| {
            let mut group = SignGroup {
                label: label.to_owned(),
                sign,
                effect: Effect::of_sign(sign).name().to_owned(),
                neurons: 0,
                outgoing: Tally::default(),
            };
            for (row, _) in signs.iter().enumerate().filter(|&(_, &s)| s == sign) {
                group.neurons += 1;
                group.outgoing.edges += signed.outgoing[row].edges;
                group.outgoing.contacts += signed.outgoing[row].contacts;
            }
            group
        })
        .collect();

    let manifest = Manifest {
        format_version: super::container::FORMAT_VERSION,
        dataset: dataset.to_owned(),
        builder: manifest::builder(),
        identity: manifest::identity(dataset, &files, policy),
        sources: files,
        policy: policy.clone(),
        neurons: NeuronAccount {
            source_rows: listed.len() as u64,
            removed: Vec::new(),
            kept: listed.len() as u64,
        },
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

/// Reads the neuron list: a header `,Completed`, then `identifier,True|False` rows.
fn read_neuron_list(path: &Path) -> Result<Vec<(u64, bool)>, DataError> {
    let text = fs::read_to_string(path).map_err(|error| DataError::io(path, error))?;
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default();
    if header != ",Completed" {
        return Err(DataError::source(
            path,
            format!("the header is '{header}', expected ',Completed'"),
        ));
    }
    let mut neurons = Vec::new();
    for (number, line) in lines.enumerate() {
        if line.is_empty() {
            continue;
        }
        let parsed = line.split_once(',').and_then(|(id, completed)| {
            let completed = match completed {
                "True" => true,
                "False" => false,
                _ => return None,
            };
            Some((id.parse::<u64>().ok()?, completed))
        });
        neurons.push(parsed.ok_or_else(|| {
            DataError::source(path, format!("line {}: cannot read '{line}'", number + 2))
        })?);
    }
    if u32::try_from(neurons.len()).is_err() {
        return Err(DataError::source(path, "more neurons than fit 32 bits"));
    }
    Ok(neurons)
}
