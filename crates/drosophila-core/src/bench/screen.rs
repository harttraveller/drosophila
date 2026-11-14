//! A screen: one experiment, many candidates, each silenced or driven in turn.
//!
//! A screen answers "which cell types does this result depend on?" without a
//! guess being built in. The candidates are cell types, listed by hand or
//! found in the graph as everything that lies on a short, strong path between
//! two groups of neurons.

use arrow_array::Array;
use serde::{Deserialize, Serialize};

use super::experiment::{Bench, Experiment, Keep, Summary};
use super::variant::{Hold, Variant};
use crate::data::{GraphFile, Selector};
use crate::kernel::Graph;
use crate::sim::SimError;

fn wrong(message: String) -> SimError {
    SimError::World(message)
}

/// Which cell types a screen tries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Candidates {
    /// These types.
    Types(Vec<String>),
    /// Every type with a neuron on a path from one group to another of at most
    /// `hops` connections, each of at least `min_contacts` contacts. The types
    /// with the most neurons on such paths come first, and `limit` keeps that
    /// many.
    Between {
        from: Selector,
        to: Selector,
        hops: u32,
        #[serde(default = "five")]
        min_contacts: u32,
        #[serde(default)]
        limit: Option<usize>,
    },
}

fn five() -> u32 {
    5
}

fn two() -> u64 {
    2
}

/// A screen. See the module's documentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    pub name: String,
    #[serde(default)]
    pub about: String,
    /// The experiment each candidate is tried in. Its own variants and
    /// expectations are not used; its base, protocol and readings are.
    pub experiment: Experiment,
    /// The measure the candidates are ranked by.
    pub measure: String,
    pub candidates: Candidates,
    /// Drive each candidate at this many events per second. Without it each
    /// candidate is silenced.
    #[serde(default)]
    pub activate: Option<f64>,
    #[serde(default = "two")]
    pub seeds: u64,
}

/// One candidate's result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenRow {
    /// The cell type, and how many neurons it has.
    pub kind: String,
    pub neurons: usize,
    pub measure: Summary,
    /// The measure's mean less its mean with nothing done.
    pub change: f64,
}

/// What a screen gave: the candidates, the one that changed the measure most
/// first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenReport {
    pub screen: String,
    pub measure: String,
    /// The measure with nothing done.
    pub intact: Summary,
    pub rows: Vec<ScreenRow>,
}

impl ScreenReport {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a report is plain data")
    }

    /// The report as a Markdown table.
    pub fn markdown(&self) -> String {
        let mut out = format!(
            "## {}\n\n`{}` with nothing done: {:.3} ± {:.3}. {} candidates.\n\n",
            self.screen,
            self.measure,
            self.intact.mean,
            self.intact.spread,
            self.rows.len()
        );
        out += "| Cell type | Neurons | Measure | Change |\n|---|---|---|---|\n";
        for row in &self.rows {
            out += &format!(
                "| `{}` | {} | {:.3} ± {:.3} | {:+.3} |\n",
                row.kind, row.neurons, row.measure.mean, row.measure.spread, row.change
            );
        }
        out
    }
}

/// The neurons on a path of at most `hops` connections from any of `from` to
/// any of `to`, counting only connections of at least `min_contacts` contacts.
/// The two groups themselves are left out. Ascending.
pub fn between(graph: &Graph, from: &[u32], to: &[u32], hops: u32, min_contacts: u32) -> Vec<u32> {
    let neurons = graph.neuron_count();
    let far = u32::MAX;
    let strong = |count: i16| u32::from(count.unsigned_abs()) >= min_contacts;
    // Forwards: the fewest connections from the first group.
    let mut out = vec![far; neurons];
    let mut edge: Vec<u32> = from.to_vec();
    for &neuron in from {
        out[neuron as usize] = 0;
    }
    for depth in 1..=hops {
        let mut next = Vec::new();
        for &source in &edge {
            let (targets, counts) = graph.out_edges(source);
            for (&target, &count) in targets.iter().zip(counts) {
                if strong(count) && out[target as usize] == far {
                    out[target as usize] = depth;
                    next.push(target);
                }
            }
        }
        edge = next;
    }
    // Backwards: the fewest connections to the second group. The graph is
    // stored by source, so each pass goes over every connection once.
    let mut back = vec![far; neurons];
    for &neuron in to {
        back[neuron as usize] = 0;
    }
    for depth in 1..=hops {
        let mut found = Vec::new();
        for source in 0..neurons {
            if back[source] != far {
                continue;
            }
            let (targets, counts) = graph.out_edges(source as u32);
            if targets
                .iter()
                .zip(counts)
                .any(|(&target, &count)| strong(count) && back[target as usize] == depth - 1)
            {
                found.push(source);
            }
        }
        for source in found {
            back[source] = depth;
        }
    }
    (0..neurons)
        .filter(|&neuron| {
            let (there, on) = (out[neuron], back[neuron]);
            there != far && on != far && there >= 1 && on >= 1 && there + on <= hops
        })
        .map(|neuron| neuron as u32)
        .collect()
}

impl Screen {
    pub fn from_json(json: &str) -> Result<Self, SimError> {
        serde_json::from_str(json).map_err(|error| wrong(format!("screen: {error}")))
    }

    /// Reads a screen file. In place of `experiment` it may give
    /// `experiment_file`, the path of an experiment file from its own folder.
    pub fn from_file(path: &std::path::Path) -> Result<Self, SimError> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| wrong(format!("{}: {error}", path.display())))?;
        let mut value: serde_json::Value =
            serde_json::from_str(&text).map_err(|error| wrong(format!("screen: {error}")))?;
        if let Some(object) = value.as_object_mut()
            && let Some(name) = object.remove("experiment_file")
        {
            let name = name
                .as_str()
                .ok_or_else(|| wrong("screen: `experiment_file` is a path".to_owned()))?;
            let folder = path.parent().unwrap_or_else(|| std::path::Path::new("."));
            let experiment = Experiment::from_file(&folder.join(name))?;
            let experiment = serde_json::to_value(experiment)
                .map_err(|error| wrong(format!("screen: {error}")))?;
            object.insert("experiment".to_owned(), experiment);
        }
        serde_json::from_value(value).map_err(|error| wrong(format!("screen: {error}")))
    }

    /// The cell types the screen tries, with the number of neurons of each.
    pub fn kinds(&self, file: &GraphFile, graph: &Graph) -> Result<Vec<(String, usize)>, SimError> {
        let data = |error: crate::data::DataError| wrong(format!("{}: {error}", self.name));
        let table = file.neurons();
        let types = table.strings("type").map_err(data)?;
        let count = |kind: &str| -> Result<usize, SimError> {
            Ok(table
                .select(&Selector::new([("type", vec![kind])]))
                .map_err(data)?
                .len())
        };
        match &self.candidates {
            Candidates::Types(kinds) => kinds
                .iter()
                .map(|kind| {
                    let neurons = count(kind)?;
                    if neurons == 0 {
                        return Err(wrong(format!("{}: no neuron of type {kind}", self.name)));
                    }
                    Ok((kind.clone(), neurons))
                })
                .collect(),
            Candidates::Between {
                from,
                to,
                hops,
                min_contacts,
                limit,
            } => {
                let from = table.select(from).map_err(data)?;
                let to = table.select(to).map_err(data)?;
                if from.is_empty() || to.is_empty() {
                    return Err(wrong(format!(
                        "{}: a group the candidates lie between is empty",
                        self.name
                    )));
                }
                let mut on_path: Vec<(String, usize)> = Vec::new();
                for neuron in between(graph, &from, &to, *hops, *min_contacts) {
                    let row = neuron as usize;
                    if !types.is_valid(row) {
                        continue;
                    }
                    let kind = types.value(row);
                    match on_path.iter_mut().find(|(known, _)| known == kind) {
                        Some((_, seen)) => *seen += 1,
                        None => on_path.push((kind.to_owned(), 1)),
                    }
                }
                on_path.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                on_path.truncate(limit.unwrap_or(usize::MAX));
                on_path
                    .into_iter()
                    .map(|(kind, _)| Ok((kind.clone(), count(&kind)?)))
                    .collect()
            }
        }
    }

    /// Runs the screen: the experiment with nothing done, and once for each
    /// candidate.
    pub fn run(&self, bench: &Bench<'_>) -> Result<ScreenReport, SimError> {
        // The candidates are looked for in the graph the experiment runs on.
        let base = Variant {
            name: "intact".to_owned(),
            extends: self.experiment.base.clone(),
            ..Variant::default()
        }
        .resolved(&[])?;
        let graph = base.graph(bench.file)?;
        let kinds = self.kinds(bench.file, &graph)?;
        let mut experiment = self.experiment.clone();
        experiment.expect.clear();
        experiment.seeds = self.seeds;
        experiment.variants = kinds
            .iter()
            .map(|(kind, _)| {
                let neurons = Selector::new([("type", vec![kind.clone()])]);
                let mut variant = Variant {
                    name: kind.clone(),
                    ..Variant::default()
                };
                match self.activate {
                    Some(rate) => variant.hold.push(Hold {
                        neurons,
                        rate: Some(rate),
                        current: None,
                    }),
                    None => variant.silence.push(neurons),
                }
                variant
            })
            .collect();
        let report = bench.run(&experiment, Keep::default())?;
        let measure = |name: &str| -> Result<Summary, SimError> {
            report
                .arm(name)
                .and_then(|arm| arm.measures.get(&self.measure).copied())
                .ok_or_else(|| wrong(format!("{}: no measure called {}", self.name, self.measure)))
        };
        let intact = measure("intact")?;
        let mut rows = Vec::with_capacity(kinds.len());
        for (kind, neurons) in kinds {
            let found = measure(&kind)?;
            rows.push(ScreenRow {
                kind,
                neurons,
                measure: found,
                change: found.mean - intact.mean,
            });
        }
        rows.sort_by(|a, b| {
            b.change
                .abs()
                .total_cmp(&a.change.abs())
                .then_with(|| a.kind.cmp(&b.kind))
        });
        Ok(ScreenReport {
            screen: self.name.clone(),
            measure: self.measure.clone(),
            intact,
            rows,
        })
    }
}
