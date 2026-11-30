//! A screen: one experiment, many candidates, the same change made to each in
//! turn.
//!
//! A screen answers "which neurons does this result depend on?" without a
//! guess being built in. A candidate is a group of neurons: by default one
//! cell type. The candidates are listed by hand, picked by a selector, or
//! found in the graph as everything on a short, strong path between two
//! groups. The change is any variant, written with `"$candidate"` where the
//! candidate's selector goes: silence it (the default), drive it, give it a
//! sign, scale its connections to something.

use std::path::Path;

use arrow_array::Array;
use serde::{Deserialize, Serialize};

use super::experiment::{Bench, Experiment, Keep, Summary};
use super::variant::Variant;
use crate::data::{GraphFile, Selector};
use crate::kernel::Graph;
use crate::sim::SimError;

fn wrong(message: String) -> SimError {
    SimError::World(message)
}

/// Which groups of neurons a screen tries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Candidates {
    /// These cell types.
    Types(Vec<String>),
    /// The neurons a selector picks, one candidate for each value they have in
    /// the column the screen groups by.
    Where(Selector),
    /// The neurons on a path from one group to another of at most `hops`
    /// connections, each of at least `min_contacts` contacts; of those, only
    /// the ones `among` picks, if it is given. The paths are looked for in the
    /// graph file's own graph, with every connection in it, so that a neuron
    /// the experiment's base has cut off can still be a candidate. The groups
    /// with the most neurons on such paths come first, and `limit` keeps that
    /// many.
    Between {
        from: Selector,
        to: Selector,
        hops: u32,
        #[serde(default = "five")]
        min_contacts: u32,
        #[serde(default)]
        among: Option<Selector>,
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

fn by_type() -> String {
    "type".to_owned()
}

/// A screen. See the module's documentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    pub name: String,
    #[serde(default)]
    pub about: String,
    /// The experiment each candidate is tried in. Its expectations are not
    /// used; its base, protocol, readings and variants are.
    pub experiment: Experiment,
    /// The arm of the experiment every candidate starts from and is compared
    /// with. `intact` if not given.
    #[serde(default)]
    pub on: Option<String>,
    /// The measure the candidates are ranked by.
    pub measure: String,
    pub candidates: Candidates,
    /// The column of the neuron table that makes a candidate: `type` unless
    /// another is given (`supertype`, `class`, `transmitter`, ...).
    #[serde(default = "by_type")]
    pub by: String,
    /// What is done to each candidate: a variant, as JSON, in which the text
    /// `"$candidate"` stands wherever the candidate's selector goes. Without
    /// one, each candidate is silenced.
    #[serde(default)]
    pub change: Option<serde_json::Value>,
    /// Short for a change that drives each candidate at this many events per
    /// second.
    #[serde(default)]
    pub activate: Option<f64>,
    #[serde(default = "two")]
    pub seeds: u64,
}

/// One candidate's result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenRow {
    /// The candidate: its value in the column the screen groups by, and how
    /// many neurons it has.
    pub kind: String,
    pub neurons: usize,
    pub measure: Summary,
    /// The measure's mean less its mean in the arm the screen starts from.
    pub change: f64,
}

/// What a screen gave: the candidates, the one that changed the measure most
/// first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenReport {
    pub screen: String,
    pub measure: String,
    /// The arm the candidates started from, and the measure in it.
    pub on: String,
    pub reference: Summary,
    pub rows: Vec<ScreenRow>,
}

impl ScreenReport {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a report is plain data")
    }

    /// The report as a Markdown table.
    pub fn markdown(&self) -> String {
        let mut out = format!(
            "## {}\n\n`{}` in **{}**: {:.3} ± {:.3}. {} candidates.\n\n",
            self.screen,
            self.measure,
            self.on,
            self.reference.mean,
            self.reference.spread,
            self.rows.len()
        );
        out += "| Candidate | Neurons | Measure | Change |\n|---|---|---|---|\n";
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

/// Puts a candidate's selector wherever the text `"$candidate"` stands.
fn fill(value: &mut serde_json::Value, selector: &serde_json::Value) {
    match value {
        serde_json::Value::String(text) if text == "$candidate" => *value = selector.clone(),
        serde_json::Value::Array(items) => items.iter_mut().for_each(|item| fill(item, selector)),
        serde_json::Value::Object(fields) => {
            fields.values_mut().for_each(|item| fill(item, selector));
        }
        _ => {}
    }
}

impl Screen {
    fn normalize(mut self) -> Result<Self, SimError> {
        let fixed = |names: &mut Vec<String>| {
            for name in names {
                *name = Variant::fixed(name).to_owned();
            }
        };
        fixed(&mut self.experiment.base);
        for variant in &mut self.experiment.variants {
            fixed(&mut variant.extends);
        }
        if self
            .experiment
            .variants
            .iter()
            .any(|variant| variant.name.is_empty())
        {
            return Err(wrong(format!(
                "{}: every variant needs a name",
                self.experiment.name
            )));
        }
        Ok(self)
    }

    pub fn from_json(json: &str) -> Result<Self, SimError> {
        let screen: Self =
            serde_json::from_str(json).map_err(|error| wrong(format!("screen: {error}")))?;
        screen.normalize()
    }

    /// Reads a screen file. In place of `experiment` it may give
    /// `experiment_file`, the path of an experiment file from its own folder.
    pub fn from_file(path: &Path) -> Result<Self, SimError> {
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
            let folder = path.parent().unwrap_or_else(|| Path::new("."));
            let experiment = Experiment::from_file(&folder.join(name))?;
            let experiment = serde_json::to_value(experiment)
                .map_err(|error| wrong(format!("screen: {error}")))?;
            object.insert("experiment".to_owned(), experiment);
        }
        let screen: Self =
            serde_json::from_value(value).map_err(|error| wrong(format!("screen: {error}")))?;
        screen.normalize()
    }

    /// The candidates: for each, its value in the column the screen groups by,
    /// the selector that picks it, and how many neurons that is.
    pub fn kinds(&self, file: &GraphFile) -> Result<Vec<(String, Selector, usize)>, SimError> {
        let data = |error: crate::data::DataError| wrong(format!("{}: {error}", self.name));
        let table = file.neurons();
        let column = table.strings(&self.by).map_err(data)?;
        // The values a set of rows has in the column, with how many rows have
        // each, the most first.
        let grouped = |rows: &[u32]| {
            let mut seen: Vec<(String, usize)> = Vec::new();
            for &row in rows {
                let row = row as usize;
                if !column.is_valid(row) {
                    continue;
                }
                let value = column.value(row);
                match seen.iter_mut().find(|(known, _)| known == value) {
                    Some((_, count)) => *count += 1,
                    None => seen.push((value.to_owned(), 1)),
                }
            }
            seen.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            seen
        };
        // A candidate's selector: its value in the column, within `among`.
        let pick = |value: &str, among: Option<&Selector>| {
            let mut selector = among
                .cloned()
                .unwrap_or_else(|| Selector::new::<String, String>([]));
            selector.0.insert(self.by.clone(), vec![value.to_owned()]);
            selector
        };
        let (values, among): (Vec<String>, Option<&Selector>) = match &self.candidates {
            Candidates::Types(kinds) => (kinds.clone(), None),
            Candidates::Where(selector) => {
                let rows = table.select(selector).map_err(data)?;
                (
                    grouped(&rows).into_iter().map(|(value, _)| value).collect(),
                    Some(selector),
                )
            }
            Candidates::Between {
                from,
                to,
                hops,
                min_contacts,
                among,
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
                let mut rows = between(file.graph(), &from, &to, *hops, *min_contacts);
                if let Some(among) = among {
                    let allowed = table.select(among).map_err(data)?;
                    rows.retain(|row| allowed.binary_search(row).is_ok());
                }
                let mut values = grouped(&rows);
                values.truncate(limit.unwrap_or(usize::MAX));
                (
                    values.into_iter().map(|(value, _)| value).collect(),
                    among.as_ref(),
                )
            }
        };
        values
            .into_iter()
            .map(|value| {
                let selector = pick(&value, among);
                let neurons = table.select(&selector).map_err(data)?.len();
                if neurons == 0 {
                    return Err(wrong(format!(
                        "{}: no neuron with {} {value}",
                        self.name, self.by
                    )));
                }
                Ok((value, selector, neurons))
            })
            .collect()
    }

    /// Runs the screen: the arm it starts from, and that arm once more for
    /// each candidate with the change made to it.
    pub fn run(&self, bench: &Bench<'_>) -> Result<ScreenReport, SimError> {
        let on = self.on.clone().unwrap_or_else(|| "intact".to_owned());
        let change = match (&self.change, self.activate) {
            (Some(change), None) => change.clone(),
            (None, Some(rate)) => {
                serde_json::json!({"hold": [{"where": "$candidate", "rate": rate}]})
            }
            (None, None) => serde_json::json!({"silence": ["$candidate"]}),
            (Some(_), Some(_)) => {
                return Err(wrong(format!(
                    "{}: give `change` or `activate`, not both",
                    self.name
                )));
            }
        };
        let kinds = self.kinds(bench.file)?;
        let mut experiment = self.experiment.clone();
        experiment.expect.clear();
        experiment.seeds = self.seeds;
        let mut run = vec![on.clone()];
        for (kind, selector, _) in &kinds {
            let mut value = change.clone();
            let selector = serde_json::to_value(selector).expect("a selector is plain data");
            fill(&mut value, &selector);
            let mut variant: Variant = serde_json::from_value(value)
                .map_err(|error| wrong(format!("{}: change: {error}", self.name)))?;
            // A name no arm of the experiment has: the candidates are told
            // apart from the arms.
            variant.name = format!("candidate {kind}");
            if on != "intact" {
                variant.extends.insert(0, on.clone());
            }
            run.push(variant.name.clone());
            experiment.variants.push(variant);
        }
        let report = bench.run_arms(&experiment, Keep::default(), Some(&run))?;
        let measure = |name: &str| -> Result<Summary, SimError> {
            report
                .arm(name)
                .and_then(|arm| arm.measures.get(&self.measure).copied())
                .ok_or_else(|| wrong(format!("{}: no measure called {}", self.name, self.measure)))
        };
        let reference = measure(&on)?;
        let mut rows = Vec::with_capacity(kinds.len());
        for (kind, _, neurons) in kinds {
            let found = measure(&format!("candidate {kind}"))?;
            rows.push(ScreenRow {
                kind,
                neurons,
                measure: found,
                change: found.mean - reference.mean,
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
            on,
            reference,
            rows,
        })
    }
}
