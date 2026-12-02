//! An experiment as data, and the bench that runs it.
//!
//! An experiment file says what is done to the fly (the protocol), what is read
//! from it (groups of neurons, and whatever the protocol itself reports), which
//! variants of the fly are compared, and what is expected of each. The bench
//! runs every variant over the same seeds and reports each measure for each
//! variant, with its spread, and whether each expectation was met.
//!
//! Two kinds of protocol:
//!
//! - **`brain`**: the brain alone under the harness, with no body. Sensor
//!   values and held inputs are switched on and off at stated times, and
//!   measures are taken over a window.
//! - **`world`**: a scenario, with the body and the world. The measures are the
//!   scenario's score terms, and the same readings of neurons and actions over
//!   the whole run.
//!
//! The measures of every run are: each group named under `read`, as spikes per
//! second per neuron; `v:<name>` for each group named under `read_voltage`, as
//! the mean voltage of its neurons in millivolts above rest, for neurons that do
//! not spike; `spikes`, the whole network's spikes per second; and `act:<name>`
//! for every actuator value, as its mean (for an event, how many times a second
//! it fired).
//!
//! An arm called `intact` is always run: the experiment's `base` and nothing
//! else. Expectations compare a variant with it unless they say otherwise.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use serde::{Deserialize, Serialize};

use super::parallel;
use super::variant::{Hold, Variant};
use crate::data::{GraphFile, Selector};
use crate::harness::{Direction, Harness, Layout};
use crate::kernel::{Kernel, Model};
use crate::sim::{Fly, Lamina, Light, Options, Scenario, SimError, WorldRecording};

fn wrong(message: String) -> SimError {
    SimError::World(message)
}

/// A stretch of a `brain` protocol during which some inputs are on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Seconds from the start. Without an end it lasts to the end of the run.
    #[serde(default)]
    pub from: f64,
    #[serde(default)]
    pub until: Option<f64>,
    /// Sensor values by name: `taste_labellum.sugar`, `walk_drive`.
    #[serde(default)]
    pub sensors: BTreeMap<String, f64>,
    /// Inputs held on neurons directly.
    #[serde(default)]
    pub hold: Vec<Hold>,
}

/// What is done to the fly. See the module's documentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Protocol {
    Brain {
        seconds: f64,
        #[serde(default)]
        steps: Vec<Step>,
        /// The seconds between which measures are taken. The whole run if not
        /// given.
        #[serde(default)]
        window: Option<[f64; 2]>,
    },
    World {
        /// The scenario, written out here, or
        #[serde(default)]
        scenario: Option<Box<Scenario>>,
        /// the path of a scenario file, from the experiment file's folder.
        #[serde(default)]
        scenario_file: Option<String>,
    },
}

/// How a measure is expected to stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    /// Above the arm it is compared with, by more than `by` and than the noise.
    Higher,
    Lower,
    /// Within `by`, or within the noise, of the arm it is compared with.
    Same,
    /// Above `value`, by more than the noise.
    Above,
    Below,
}

/// What a source says should happen, stated so that it can be checked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expectation {
    pub measure: String,
    /// The arm the expectation is about.
    pub variant: String,
    pub is: Relation,
    /// The arm it is compared with, for `higher`, `lower` and `same`. `intact`
    /// if not given.
    #[serde(default)]
    pub than: Option<String>,
    /// The smallest difference that counts, in the measure's own units.
    #[serde(default)]
    pub by: f64,
    /// The level, for `above` and `below`.
    #[serde(default)]
    pub value: f64,
    /// What the fly does, in the source's words or close to them, and where
    /// that is said.
    #[serde(default)]
    pub in_fly: String,
    #[serde(default)]
    pub source: String,
}

/// An experiment. See the module's documentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experiment {
    pub name: String,
    #[serde(default)]
    pub about: String,
    /// The article the experiment is taken from, as (Author Year).
    #[serde(default)]
    pub source: String,
    /// Variants every arm starts from, by name: usually a preset.
    #[serde(default)]
    pub base: Vec<String>,
    #[serde(default)]
    pub variants: Vec<Variant>,
    pub protocol: Protocol,
    /// Groups of neurons to read, by a name of your choosing.
    #[serde(default)]
    pub read: BTreeMap<String, Selector>,
    /// Groups of neurons whose voltage is read, by a name of your choosing: the
    /// measure `v:<name>` is the group's mean voltage above rest, in millivolts,
    /// taken at the end of each tick.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub read_voltage: BTreeMap<String, Selector>,
    #[serde(default)]
    pub expect: Vec<Expectation>,
    #[serde(default = "twelve")]
    pub seeds: u64,
    /// The length of a tick, ms.
    #[serde(default = "twenty")]
    pub tick_ms: f64,
    /// Held back: not to be looked at while the model or the typing is being
    /// changed, so that it can test the result.
    #[serde(default)]
    pub held_out: bool,
}

fn twelve() -> u64 {
    12
}

fn twenty() -> f64 {
    20.0
}

impl Experiment {
    pub fn from_json(json: &str) -> Result<Self, SimError> {
        let mut experiment: Self =
            serde_json::from_str(json).map_err(|error| wrong(format!("experiment: {error}")))?;
        // `latest` is a pointer that moves; what is run and reported is the
        // preset it points to now, by its own name.
        let fixed = |names: &mut Vec<String>| {
            for name in names {
                *name = Variant::fixed(name).to_owned();
            }
        };
        fixed(&mut experiment.base);
        for variant in &mut experiment.variants {
            fixed(&mut variant.extends);
        }
        if experiment
            .variants
            .iter()
            .any(|variant| variant.name.is_empty())
        {
            return Err(wrong(format!(
                "{}: every variant needs a name",
                experiment.name
            )));
        }
        Ok(experiment)
    }

    /// Reads an experiment file, and the scenario file it names if it names one.
    pub fn from_file(path: &Path) -> Result<Self, SimError> {
        let read = |path: &Path| {
            std::fs::read_to_string(path)
                .map_err(|error| wrong(format!("{}: {error}", path.display())))
        };
        let mut experiment = Self::from_json(&read(path)?)?;
        if let Protocol::World {
            scenario,
            scenario_file,
        } = &mut experiment.protocol
            && scenario.is_none()
            && let Some(name) = scenario_file
        {
            let folder = path.parent().unwrap_or_else(|| Path::new("."));
            *scenario = Some(Box::new(Scenario::from_json(&read(&folder.join(name))?)?));
        }
        Ok(experiment)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("an experiment is plain data")
    }

    /// The groups whose voltage is read, as rows of a file's neuron table.
    pub(super) fn voltage_groups(
        &self,
        file: &GraphFile,
    ) -> Result<Vec<(String, Vec<u32>)>, SimError> {
        self.read_voltage
            .iter()
            .map(|(name, selector)| {
                let rows = file.neurons().select(selector).map_err(|error| {
                    wrong(format!("{}: read_voltage {name}: {error}", self.name))
                })?;
                if rows.is_empty() {
                    return Err(wrong(format!(
                        "{}: read_voltage {name}: {} picks no neuron",
                        self.name,
                        selector.to_json()
                    )));
                }
                Ok((name.clone(), rows))
            })
            .collect()
    }

    /// The arms, resolved: `intact` first, then each variant, each starting
    /// from the experiment's base.
    pub fn arms(&self) -> Result<Vec<Variant>, SimError> {
        let mut listed: Vec<Variant> = Vec::new();
        if !self.variants.iter().any(|variant| variant.name == "intact") {
            listed.push(Variant {
                name: "intact".to_owned(),
                ..Variant::default()
            });
        }
        listed.extend(self.variants.iter().cloned());
        let mut known = Vec::new();
        let mut arms = Vec::new();
        for mut variant in listed {
            if arms.iter().any(|arm: &Variant| arm.name == variant.name) {
                return Err(wrong(format!(
                    "{}: two variants are called {}",
                    self.name, variant.name
                )));
            }
            let mut extends = self.base.clone();
            extends.append(&mut variant.extends);
            variant.extends = extends;
            arms.push(variant.resolved(&known)?);
            // A later variant extends this one as it was written, base and all.
            known.push(variant);
        }
        Ok(arms)
    }
}

/// A mean and a standard deviation over runs.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Summary {
    pub mean: f64,
    pub spread: f64,
}

impl Summary {
    fn of(values: &[f64]) -> Self {
        let count = values.len() as f64;
        if values.is_empty() {
            return Self::default();
        }
        let mean = values.iter().sum::<f64>() / count;
        let spread = if values.len() > 1 {
            (values
                .iter()
                .map(|value| (value - mean).powi(2))
                .sum::<f64>()
                / (count - 1.0))
                .sqrt()
        } else {
            0.0
        };
        Self { mean, spread }
    }
}

/// Measures tick by tick, for one run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    pub tick_ms: f64,
    /// Per measure, one value per tick: a group's spikes per second per
    /// neuron in that tick, or an actuator value.
    pub series: BTreeMap<String, Vec<f32>>,
}

/// One arm's results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arm {
    pub name: String,
    /// What the arm changes beyond the experiment's base.
    pub changes: Vec<String>,
    pub measures: BTreeMap<String, Summary>,
    /// Every measure of every run, in the order of the seeds.
    pub runs: Vec<BTreeMap<String, f64>>,
    /// The first seed's run, tick by tick, if asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<Trace>,
    /// The first seed's run in a world, to play back, if asked for. The fly
    /// to play it on is this arm's variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording: Option<WorldRecording>,
    /// The arm's variant, with everything it extends folded in.
    pub variant: Variant,
}

/// Whether an expectation was met, and the numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub expectation: Expectation,
    pub met: bool,
    /// The arm's mean, the mean it was compared with (or the level), and the
    /// noise: twice the standard error of what was compared.
    pub found: f64,
    pub against: f64,
    pub noise: f64,
}

/// Everything an experiment gave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub experiment: String,
    pub about: String,
    pub source: String,
    pub held_out: bool,
    /// The identities of the graph file and the harness.
    pub graph: String,
    pub harness: String,
    pub seeds: u64,
    /// What every arm starts from: the experiment's base, by name, and what
    /// that changes from the graph file and the published model.
    pub base: Vec<String>,
    pub base_changes: Vec<String>,
    /// For a `world` protocol: what in the run was not the fly's own.
    pub engineered: Vec<String>,
    pub arms: Vec<Arm>,
    pub outcomes: Vec<Outcome>,
}

impl Report {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a report is plain data")
    }

    /// An arm by name.
    pub fn arm(&self, name: &str) -> Option<&Arm> {
        self.arms.iter().find(|arm| arm.name == name)
    }

    /// The share of the expectations that were met, if there are any.
    pub fn score(&self) -> Option<f64> {
        if self.outcomes.is_empty() {
            return None;
        }
        let met = self.outcomes.iter().filter(|outcome| outcome.met).count();
        Some(met as f64 / self.outcomes.len() as f64)
    }

    /// The report as Markdown: what each arm changes, a table of every measure
    /// that is not zero everywhere, and the expectations.
    pub fn markdown(&self) -> String {
        let mut out = format!("## {}\n\n", self.experiment);
        if !self.about.is_empty() {
            out += &format!("{}\n\n", self.about);
        }
        if !self.source.is_empty() {
            out += &format!("Source: {}.\n\n", self.source);
        }
        out += &format!(
            "Graph `{}`, harness `{}`, {} seeds{}.\n\n",
            &self.graph[..self.graph.len().min(16)],
            &self.harness[..self.harness.len().min(16)],
            self.seeds,
            if self.held_out { ", held out" } else { "" }
        );
        if !self.base.is_empty() {
            out += &format!(
                "Every arm starts from `{}`: {}.\n\n",
                self.base.join("`, `"),
                self.base_changes.join("; ")
            );
        }
        for arm in &self.arms {
            let changes = if arm.changes.is_empty() {
                "nothing more".to_owned()
            } else {
                arm.changes.join("; ")
            };
            out += &format!("- **{}**: {changes}\n", arm.name);
        }
        if !self.engineered.is_empty() {
            out += &format!("\nNot the fly's own: {}.\n", self.engineered.join("; "));
        }
        out += "\n| Measure |";
        for arm in &self.arms {
            out += &format!(" {} |", arm.name);
        }
        out += &format!("\n|---|{}\n", "---|".repeat(self.arms.len()));
        let all_names: std::collections::BTreeSet<&String> = self
            .arms
            .iter()
            .flat_map(|arm| arm.measures.keys())
            .collect();
        let names: Vec<&String> = all_names
            .into_iter()
            .filter(|name| {
                self.arms.iter().any(|arm| {
                    arm.measures
                        .get(*name)
                        .is_some_and(|summary| summary.mean != 0.0 || summary.spread != 0.0)
                })
            })
            .collect();
        for name in names {
            out += &format!("| `{name}` |");
            for arm in &self.arms {
                match arm.measures.get(name) {
                    Some(summary) => {
                        out += &format!(" {} ± {} |", number(summary.mean), number(summary.spread));
                    }
                    None => out += " — |",
                }
            }
            out += "\n";
        }
        if !self.outcomes.is_empty() {
            out += "\n| Expected | Found | Met |\n|---|---|---|\n";
            for outcome in &self.outcomes {
                let expectation = &outcome.expectation;
                let said = match expectation.is {
                    Relation::Higher | Relation::Lower | Relation::Same => format!(
                        "`{}` in **{}** {} than in **{}**",
                        expectation.measure,
                        expectation.variant,
                        match expectation.is {
                            Relation::Higher => "higher",
                            Relation::Lower => "lower",
                            _ => "no different",
                        },
                        expectation.than.as_deref().unwrap_or("intact")
                    ),
                    Relation::Above | Relation::Below => format!(
                        "`{}` in **{}** {} {}",
                        expectation.measure,
                        expectation.variant,
                        if expectation.is == Relation::Above {
                            "above"
                        } else {
                            "below"
                        },
                        number(expectation.value)
                    ),
                };
                let source = if expectation.source.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", expectation.source)
                };
                out += &format!(
                    "| {said}{source} | {} against {}, noise {} | {} |\n",
                    number(outcome.found),
                    number(outcome.against),
                    number(outcome.noise),
                    if outcome.met { "yes" } else { "**no**" }
                );
            }
        }
        out
    }
}

/// A number with about three figures.
fn number(value: f64) -> String {
    let size = value.abs();
    if value == 0.0 {
        "0".to_owned()
    } else if size >= 100.0 {
        format!("{value:.0}")
    } else if size >= 10.0 {
        format!("{value:.1}")
    } else if size >= 1.0 {
        format!("{value:.2}")
    } else {
        format!("{value:.3}")
    }
}

/// What to keep beyond the measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Keep {
    /// The first seed's run of each arm, tick by tick.
    pub traces: bool,
    /// The first seed's run of each arm in a world, to play back.
    pub recordings: bool,
}

/// How far a run has got, read from another thread while it runs, and a way
/// to stop it.
#[derive(Debug, Default)]
pub struct Watch {
    /// The flies in the run (arms times seeds), and how many are done.
    pub total: AtomicUsize,
    pub done: AtomicUsize,
    /// Set to stop: flies that have not started are not run, and the run ends
    /// with an error.
    pub cancel: AtomicBool,
}

/// A graph file and a harness to run experiments on.
#[derive(Debug, Clone, Copy)]
pub struct Bench<'a> {
    pub file: &'a GraphFile,
    pub harness: &'a Harness,
}

/// One run's results.
pub(super) struct Run {
    pub(super) measures: BTreeMap<String, f64>,
    pub(super) trace: Option<Trace>,
    pub(super) recording: Option<WorldRecording>,
    pub(super) engineered: Vec<String>,
}

/// The readings taken each tick, added up.
pub(super) struct Meter {
    layout: Layout,
    /// Per group read: its name, the number to ask the fly with, how many
    /// neurons it has.
    groups: Vec<(String, usize, usize)>,
    /// Per actuator value: its name, and whether it is an event.
    actions: Vec<(String, bool)>,
    /// Per group whose voltage is read: its name and its neurons.
    volts: Arc<Vec<(String, Vec<u32>)>>,
    volt_sums: Vec<f64>,
    tick_ms: f64,
    ticks: u64,
    trace_ticks: usize,
    spikes: f64,
    last_total: u64,
    group_spikes: Vec<f64>,
    action_sums: Vec<f64>,
    trace: Option<BTreeMap<String, Vec<f32>>>,
}

impl Meter {
    pub(super) fn new(
        layout: &Layout,
        groups: &[(String, usize, usize)],
        volts: &Arc<Vec<(String, Vec<u32>)>>,
        tick_ms: f64,
        trace: bool,
    ) -> Self {
        let actions: Vec<(String, bool)> = layout
            .channels()
            .iter()
            .filter(|channel| channel.direction == Direction::Actuator)
            .flat_map(|channel| {
                channel.elements.iter().map(move |element| {
                    let name = if element.is_empty() {
                        channel.name.to_owned()
                    } else {
                        format!("{}.{element}", channel.name)
                    };
                    (name, channel.event)
                })
            })
            .collect();
        Self {
            layout: layout.clone(),
            group_spikes: vec![0.0; groups.len()],
            action_sums: vec![0.0; actions.len()],
            groups: groups.to_vec(),
            actions,
            volt_sums: vec![0.0; volts.len()],
            volts: Arc::clone(volts),
            tick_ms,
            ticks: 0,
            trace_ticks: 0,
            spikes: 0.0,
            last_total: 0,
            trace: trace.then(BTreeMap::new),
        }
    }

    /// Takes the readings of the tick a fly has just made. `counted` says
    /// whether the tick is inside the window the measures are taken over; the
    /// trace has every tick.
    pub(super) fn read(&mut self, fly: &Fly<f32>, acted: &[f64], counted: bool) {
        debug_assert_eq!(acted.len(), self.layout.actuator_count());
        let total = fly.brain().readout().total();
        // The count runs on from tick to tick unless something cleared it.
        let fired = if total >= self.last_total {
            total - self.last_total
        } else {
            total
        };
        self.last_total = total;
        let seconds = self.tick_ms / 1000.0;
        self.trace_ticks += 1;
        if counted {
            self.ticks += 1;
            self.spikes += fired as f64;
        }
        for (index, (name, watch, neurons)) in self.groups.iter().enumerate() {
            let spikes = fly.watched(*watch).unwrap_or(0.0);
            if counted {
                self.group_spikes[index] += spikes;
            }
            if let Some(trace) = &mut self.trace {
                trace
                    .entry(name.clone())
                    .or_default()
                    .push((spikes / (*neurons as f64 * seconds)) as f32);
            }
        }
        let rest = fly.brain().network().model().v_rest;
        for (index, (name, rows)) in self.volts.iter().enumerate() {
            let sum: f64 = rows
                .iter()
                .map(|&row| fly.brain().voltage(row) - rest)
                .sum();
            let mean = sum / rows.len() as f64;
            if counted {
                self.volt_sums[index] += mean;
            }
            if let Some(trace) = &mut self.trace {
                trace
                    .entry(format!("v:{name}"))
                    .or_default()
                    .push(mean as f32);
            }
        }
        for (index, (name, _)) in self.actions.iter().enumerate() {
            if counted {
                self.action_sums[index] += acted[index];
            }
            if let Some(trace) = &mut self.trace {
                // An action's series is started at the first tick it is not
                // zero, and padded at the front when the run ends.
                let key = format!("act:{name}");
                if acted[index] != 0.0 || trace.contains_key(&key) {
                    trace.entry(key).or_default().push(acted[index] as f32);
                }
            }
        }
    }

    pub(super) fn finish(self) -> (BTreeMap<String, f64>, Option<Trace>) {
        let seconds = (self.ticks as f64 * self.tick_ms / 1000.0).max(f64::MIN_POSITIVE);
        let ticks = (self.ticks as f64).max(1.0);
        let mut measures = BTreeMap::new();
        measures.insert("spikes".to_owned(), self.spikes / seconds);
        for ((name, _, neurons), spikes) in self.groups.iter().zip(&self.group_spikes) {
            measures.insert(name.clone(), spikes / (*neurons as f64 * seconds));
        }
        for ((name, _), sum) in self.volts.iter().zip(&self.volt_sums) {
            measures.insert(format!("v:{name}"), sum / ticks);
        }
        for ((name, event), sum) in self.actions.iter().zip(&self.action_sums) {
            let value = if *event { sum / seconds } else { sum / ticks };
            measures.insert(format!("act:{name}"), value);
        }
        let trace = self.trace.map(|mut series| {
            // An action's series starts when it first acts; pad it at the front
            // so that every series has a value for every tick.
            let length = self.trace_ticks;
            for values in series.values_mut() {
                let missing = length.saturating_sub(values.len());
                values.splice(0..0, std::iter::repeat_n(0.0, missing));
            }
            Trace {
                tick_ms: self.tick_ms,
                series,
            }
        });
        (measures, trace)
    }
}

impl Bench<'_> {
    /// A fly of a variant, at rest: on the variant's graph, with its model, its
    /// condition and everything it sets per fly. The variant should be resolved
    /// ([`Variant::resolved`]); a [`Report`]'s arms carry theirs resolved. This
    /// is the fly to replay an arm's recording on.
    pub fn fly(&self, variant: &Variant, tick_ms: f64, seed: u64) -> Result<Fly<f32>, SimError> {
        // Graded optic-lobe presets keep >50% of the brain active every step,
        // where Dense's sequential sweep without sleep/wake checks is ~2-4x
        // faster than Lazy while producing the same dynamics.
        let kernel = if !variant.graded.is_empty() || !variant.graded_rectified.is_empty() {
            Kernel::Dense
        } else {
            Kernel::Lazy
        };
        let options = Options {
            model: variant.model(Model::shiu())?,
            kernel,
            seed,
            condition: variant.condition()?,
            control_seed: variant.control_seed,
            tick_ms,
        };
        let graph = variant.graph(self.file)?;
        let harness = variant.harness(self.harness)?;
        let mut fly = Fly::<f32>::on_graph(self.file, graph, &variant.tag(), &harness, options)?;
        variant.apply(&mut fly, self.file)?;
        Ok(fly)
    }

    /// Runs an experiment: every arm over the same seeds, side by side on as
    /// many threads as the machine has.
    pub fn run(&self, experiment: &Experiment, keep: Keep) -> Result<Report, SimError> {
        self.run_arms(experiment, keep, None)
    }

    /// As [`Bench::run`], for some of the arms only, by name. The others are
    /// still what the named ones may extend.
    pub fn run_arms(
        &self,
        experiment: &Experiment,
        keep: Keep,
        only: Option<&[String]>,
    ) -> Result<Report, SimError> {
        self.run_watched(experiment, keep, only, &Watch::default())
    }

    /// As [`Bench::run_arms`], telling `watch` how many flies there are and how
    /// many are done, and stopping early if it is asked to.
    pub fn run_watched(
        &self,
        experiment: &Experiment,
        keep: Keep,
        only: Option<&[String]>,
        watch: &Watch,
    ) -> Result<Report, SimError> {
        let mut arms = experiment.arms()?;
        if let Some(only) = only {
            if let Some(missing) = only
                .iter()
                .find(|name| !arms.iter().any(|arm| &arm.name == *name))
            {
                return Err(wrong(format!(
                    "{}: no variant called {missing}",
                    experiment.name
                )));
            }
            arms.retain(|arm| only.contains(&arm.name));
        }
        if matches!(experiment.protocol, Protocol::Brain { .. })
            && let Some(arm) = arms.iter().find(|arm| arm.needs_a_world())
        {
            return Err(wrong(format!(
                "{}: variant {} changes a world, and the protocol has none",
                experiment.name, arm.name
            )));
        }
        let layout = Layout::new();
        let groups: Vec<(String, Vec<u32>)> = experiment
            .read
            .iter()
            .map(|(name, selector)| {
                let rows =
                    self.file.neurons().select(selector).map_err(|error| {
                        wrong(format!("{}: read {name}: {error}", experiment.name))
                    })?;
                if rows.is_empty() {
                    return Err(wrong(format!(
                        "{}: read {name}: {} picks no neuron",
                        experiment.name,
                        selector.to_json()
                    )));
                }
                Ok((name.clone(), rows))
            })
            .collect::<Result<_, SimError>>()?;
        let volts = Arc::new(experiment.voltage_groups(self.file)?);

        // A few arms at a time, so that only a few graphs are held at once: an
        // arm that changes signs or connections has a graph of its own. For
        // each arm one fly is made and copied for every seed.
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let together = (threads / (experiment.seeds.max(1) as usize)).clamp(1, 8);
        watch
            .total
            .store(arms.len() * experiment.seeds as usize, Ordering::Relaxed);
        watch.done.store(0, Ordering::Relaxed);
        let mut results = Vec::with_capacity(arms.len() * experiment.seeds as usize);
        for (batch, chunk) in arms.chunks(together).enumerate() {
            let first_arm = batch * together;
            let mut templates = Vec::with_capacity(chunk.len());
            for arm in chunk {
                let mut fly = self.fly(arm, experiment.tick_ms, 0)?;
                let mut watched = Vec::with_capacity(groups.len());
                for (name, rows) in &groups {
                    watched.push((name.clone(), fly.watch(rows)?, rows.len()));
                }
                templates.push((fly, watched));
            }
            let jobs: Vec<(usize, u64)> = (first_arm..first_arm + chunk.len())
                .flat_map(|arm| (0..experiment.seeds).map(move |seed| (arm, seed)))
                .collect();
            let ran = parallel(&jobs, |&(arm, seed)| -> Result<Run, SimError> {
                if watch.cancel.load(Ordering::Relaxed) {
                    return Err(wrong(format!("{}: cancelled", experiment.name)));
                }
                let result = (|| -> Result<Run, SimError> {
                    let (template, watched) = &templates[arm - first_arm];
                    let mut fly = template.clone();
                    fly.reset(Some(seed))?;
                    arms[arm].apply(&mut fly, self.file)?;
                    let first = seed == 0;
                    let meter = Meter::new(
                        &layout,
                        watched,
                        &volts,
                        experiment.tick_ms,
                        keep.traces && first,
                    );
                    match &experiment.protocol {
                        Protocol::Brain {
                            seconds,
                            steps,
                            window,
                        } => {
                            // What the arm holds on the senses and neurons is a
                            // step that lasts the whole run.
                            let mut all = vec![Step {
                                from: 0.0,
                                until: None,
                                sensors: arms[arm].sensors.clone(),
                                hold: arms[arm].hold.clone(),
                            }];
                            all.extend(steps.iter().cloned());
                            self.brain(fly, meter, *seconds, &all, &arms[arm].light, *window)
                        }
                        Protocol::World { scenario, .. } => {
                            if arms[arm].light.iter().any(Light::is_timed) {
                                return Err(wrong(format!(
                                    "{}: variant {} uses timed light, which is only for a brain protocol",
                                    experiment.name, arms[arm].name
                                )));
                            }
                            let scenario = scenario.as_deref().ok_or_else(|| {
                                wrong(format!(
                                    "{}: the world protocol has no scenario",
                                    experiment.name
                                ))
                            })?;
                            // The arm's own world: its patch, its things, and what
                            // it holds on the senses, which a world lists as an input.
                            let scenario = arms[arm].scenario(scenario)?;
                            world(&scenario, fly, meter, seed, keep.recordings && first)
                        }
                    }
                })();
                watch.done.fetch_add(1, Ordering::Relaxed);
                result
            });
            results.extend(ran);
        }

        let base_changes = Variant {
            extends: experiment.base.clone(),
            ..Variant::default()
        }
        .resolved(&[])?
        .changes();
        let mut report_arms = Vec::with_capacity(arms.len());
        let mut engineered = Vec::new();
        let mut results = results.into_iter();
        for arm in &arms {
            let mut runs = Vec::with_capacity(experiment.seeds as usize);
            let (mut trace, mut recording) = (None, None);
            for _ in 0..experiment.seeds {
                let run = results.next().expect("one result for each job")?;
                trace = trace.or(run.trace);
                recording = recording.or(run.recording);
                if engineered.is_empty() {
                    engineered = run.engineered;
                }
                runs.push(run.measures);
            }
            let measures = runs.first().map_or_else(BTreeMap::new, |first| {
                first
                    .keys()
                    .map(|name| {
                        let values: Vec<f64> = runs.iter().map(|run| run[name]).collect();
                        (name.clone(), Summary::of(&values))
                    })
                    .collect()
            });
            report_arms.push(Arm {
                name: arm.name.clone(),
                changes: arm
                    .changes()
                    .into_iter()
                    .filter(|line| !base_changes.contains(line))
                    .collect(),
                measures,
                runs,
                trace,
                recording,
                variant: arm.clone(),
            });
        }

        let mut report = Report {
            experiment: experiment.name.clone(),
            about: experiment.about.clone(),
            source: experiment.source.clone(),
            held_out: experiment.held_out,
            graph: self.file.id(),
            harness: self.harness.id(),
            seeds: experiment.seeds,
            base: experiment.base.clone(),
            base_changes,
            engineered,
            arms: report_arms,
            outcomes: Vec::new(),
        };
        for expectation in &experiment.expect {
            let outcome = judge(&report, expectation)?;
            report.outcomes.push(outcome);
        }
        Ok(report)
    }

    /// One run of a `brain` protocol.
    pub(super) fn brain(
        &self,
        mut fly: Fly<f32>,
        mut meter: Meter,
        seconds: f64,
        steps: &[Step],
        lights: &[Light],
        window: Option<[f64; 2]>,
    ) -> Result<Run, SimError> {
        let layout = fly.layout().clone();
        let tick = fly.tick_ms() / 1000.0;
        let ticks = (seconds / tick).round() as u64;
        let [from, to] = window.unwrap_or([0.0, seconds]);
        if !(from.is_finite() && to.is_finite() && from >= 0.0 && from < to && from < seconds) {
            return Err(wrong(format!(
                "invalid window [{from}, {to}] for a {seconds} s protocol"
            )));
        }
        // Per step: the slots of its sensor values, and the rows of its holds.
        let mut plans = Vec::with_capacity(steps.len());
        for step in steps {
            let mut slots = Vec::new();
            for (name, value) in &step.sensors {
                let (channel, element) = name.split_once('.').unwrap_or((name, ""));
                let found = layout
                    .channel(channel)
                    .filter(|(_, found)| found.direction == Direction::Sensor);
                let (Some(_), Some(slot)) = (found, layout.slot(channel, element)) else {
                    return Err(wrong(format!("no sensor value {name}")));
                };
                slots.push((slot, *value));
            }
            let mut holds = Vec::new();
            for hold in &step.hold {
                let rows = self
                    .file
                    .neurons()
                    .select(&hold.neurons)
                    .map_err(|error| wrong(error.to_string()))?;
                if rows.is_empty() {
                    return Err(wrong(format!("{} picks no neuron", hold.neurons.to_json())));
                }
                holds.push((hold, rows));
            }
            plans.push((step, slots, holds, false));
        }
        struct LightPlan {
            from: f64,
            until: Option<f64>,
            current: f64,
            rows: Vec<u32>,
            senders: Vec<u32>,
            on: bool,
        }
        let mut light_plans: Vec<LightPlan> = Vec::with_capacity(lights.len());
        if !lights.is_empty() {
            let graph = Arc::clone(fly.brain().network().graph());
            let lamina = Lamina::of(self.file, &graph)?;
            let senders = lamina.installed_senders(fly.brain())?;
            for light in lights {
                let (rows, chosen_senders) = lamina.light_targets(light, senders.as_deref())?;
                light_plans.push(LightPlan {
                    from: light.from.unwrap_or(0.0),
                    until: light.until,
                    current: light.current,
                    rows,
                    senders: chosen_senders,
                    on: false,
                });
            }
        }
        let suppress_senders = matches!(
            fly.condition(),
            crate::harness::Condition::BlankInput | crate::harness::Condition::NoInput
        );
        // Collect all neurons and senders touched by any hold or light so
        // overlapping holds/lights sum rather than overwrite each other.
        let mut held_rates: BTreeMap<u32, f64> = BTreeMap::new();
        let mut held_currents: BTreeMap<u32, f64> = BTreeMap::new();
        let mut held_sender_currents: BTreeMap<u32, f64> = BTreeMap::new();
        for (_, _, holds, _) in &plans {
            for (hold, rows) in holds {
                if hold.rate.is_none() && hold.current.is_none() {
                    return Err(wrong(format!(
                        "a hold on {} gives neither a rate nor a current",
                        hold.neurons.to_json()
                    )));
                }
                if hold.rate.is_some() {
                    for &row in rows {
                        held_rates.insert(row, 0.0);
                    }
                }
                if hold.current.is_some() {
                    for &row in rows {
                        held_currents.insert(row, 0.0);
                    }
                }
            }
        }
        for plan in &light_plans {
            for &row in &plan.rows {
                held_currents.insert(row, 0.0);
            }
            for &sender in &plan.senders {
                held_sender_currents.insert(sender, 0.0);
            }
        }
        for index in 0..ticks {
            let now = index as f64 * tick;
            let mut sensors = vec![0.0; layout.sensor_count()];
            let mut holds_changed = false;
            for (step, slots, holds, on) in &mut plans {
                let active =
                    now + 1e-9 >= step.from && step.until.is_none_or(|until| now + 1e-9 < until);
                if active != *on {
                    if !holds.is_empty() {
                        holds_changed = true;
                    }
                    *on = active;
                }
                if active {
                    for &(slot, value) in slots.iter() {
                        sensors[slot] += value;
                    }
                }
            }
            for plan in &mut light_plans {
                let active =
                    now + 1e-9 >= plan.from && plan.until.is_none_or(|until| now + 1e-9 < until);
                if active != plan.on {
                    holds_changed = true;
                    plan.on = active;
                }
            }
            if holds_changed {
                held_rates.values_mut().for_each(|v| *v = 0.0);
                held_currents.values_mut().for_each(|v| *v = 0.0);
                held_sender_currents.values_mut().for_each(|v| *v = 0.0);
                for (_, _, holds, on) in &plans {
                    if !*on {
                        continue;
                    }
                    for (hold, rows) in holds {
                        if let Some(rate) = hold.rate {
                            for &row in rows {
                                *held_rates.entry(row).or_insert(0.0) += rate;
                            }
                        }
                        if let Some(current) = hold.current {
                            for &row in rows {
                                *held_currents.entry(row).or_insert(0.0) += current;
                            }
                        }
                    }
                }
                for plan in &light_plans {
                    if !plan.on {
                        continue;
                    }
                    for &row in &plan.rows {
                        *held_currents.entry(row).or_insert(0.0) += plan.current;
                    }
                    let sender_current = if suppress_senders { 0.0 } else { plan.current };
                    for &sender in &plan.senders {
                        *held_sender_currents.entry(sender).or_insert(0.0) += sender_current;
                    }
                }
                for (&row, &value) in &held_rates {
                    fly.drive(crate::harness::InputKind::Rate, &[row], value)?;
                }
                for (&row, &value) in &held_currents {
                    fly.drive(crate::harness::InputKind::Current, &[row], value)?;
                }
                for (&sender, &value) in &held_sender_currents {
                    fly.brain_mut().set_sender_current(sender, value)?;
                }
            }
            let acted = fly.tick(&sensors)?;
            meter.read(&fly, &acted, now + 1e-9 >= from && now + 1e-9 < to);
        }
        let (measures, trace) = meter.finish();
        Ok(Run {
            measures,
            trace,
            recording: None,
            engineered: Vec::new(),
        })
    }
}

/// One run of a `world` protocol.
fn world(
    scenario: &Scenario,
    fly: Fly<f32>,
    mut meter: Meter,
    seed: u64,
    record: bool,
) -> Result<Run, SimError> {
    let (_, outcome) =
        scenario.play_and_watch(vec![fly], seed, if record { 25 } else { 0 }, |simulation| {
            meter.read(simulation.creatures()[0].fly(), simulation.acted(0), true);
        })?;
    let (mut measures, trace) = meter.finish();
    measures.extend(outcome.terms);
    Ok(Run {
        measures,
        trace,
        recording: record.then_some(outcome.recording),
        engineered: outcome.engineered,
    })
}

/// Two-sided 95% Student's t critical value for `df` degrees of freedom.
fn t_critical_95(df: usize) -> f64 {
    const TABLE: [f64; 30] = [
        12.7062, 4.3027, 3.1824, 2.7764, 2.5706, 2.4469, 2.3646, 2.3060, 2.2622, 2.2281, 2.2010,
        2.1788, 2.1604, 2.1448, 2.1314, 2.1199, 2.1098, 2.1009, 2.0930, 2.0860, 2.0796, 2.0739,
        2.0687, 2.0639, 2.0595, 2.0555, 2.0518, 2.0484, 2.0452, 2.0423,
    ];
    if df == 0 {
        return 0.0;
    }
    if df <= TABLE.len() {
        TABLE[df - 1]
    } else {
        let d = df as f64;
        1.95996 + 2.37227 / d + 2.8225 / (d * d)
    }
}

/// Whether a report meets an expectation.
fn judge(report: &Report, expectation: &Expectation) -> Result<Outcome, SimError> {
    let find_arm = |name: &str| -> Result<&Arm, SimError> {
        report
            .arm(name)
            .ok_or_else(|| wrong(format!("{}: no variant called {name}", report.experiment)))
    };
    let measure = |arm: &Arm| -> Result<Summary, SimError> {
        arm.measures
            .get(&expectation.measure)
            .copied()
            .ok_or_else(|| {
                wrong(format!(
                    "{}: no measure called {}",
                    report.experiment, expectation.measure
                ))
            })
    };
    let count = (report.seeds as f64).max(1.0);
    let own_arm = find_arm(&expectation.variant)?;
    let found = measure(own_arm)?;
    let own = found.spread * found.spread / count;
    let df_one = (report.seeds as usize).saturating_sub(1);
    let (against, noise) = match expectation.is {
        Relation::Above | Relation::Below => {
            let t = if df_one > 0 {
                t_critical_95(df_one)
            } else {
                0.0
            };
            (expectation.value, t * own.sqrt())
        }
        _ => {
            let other_arm = find_arm(expectation.than.as_deref().unwrap_or("intact"))?;
            let other = measure(other_arm)?;
            // Arms run on the same seeds, so use paired differences when the
            // per-seed runs are present; otherwise fall back to unpaired SE.
            let se_and_df = if own_arm.runs.len() == other_arm.runs.len() && own_arm.runs.len() >= 2
            {
                let diffs: Vec<f64> = own_arm
                    .runs
                    .iter()
                    .zip(&other_arm.runs)
                    .filter_map(|(a, b)| {
                        Some(a.get(&expectation.measure)? - b.get(&expectation.measure)?)
                    })
                    .collect();
                if diffs.len() == own_arm.runs.len() {
                    let s = Summary::of(&diffs);
                    Some((s.spread / (diffs.len() as f64).sqrt(), diffs.len() - 1))
                } else {
                    None
                }
            } else {
                None
            };
            let noise = match se_and_df {
                Some((se, df)) => t_critical_95(df) * se,
                None => {
                    let df = df_one * 2;
                    let t = if df > 0 { t_critical_95(df) } else { 0.0 };
                    t * (own + other.spread * other.spread / count).sqrt()
                }
            };
            (other.mean, noise)
        }
    };
    let difference = found.mean - against;
    let margin = expectation.by.max(noise);
    let met = match expectation.is {
        Relation::Higher | Relation::Above => difference > margin.max(1e-12),
        Relation::Lower | Relation::Below => -difference > margin.max(1e-12),
        Relation::Same => {
            if expectation.by > 0.0 {
                // Equivalence within `by`: the 95% confidence interval lies inside ±by.
                difference.abs() + noise <= expectation.by
            } else {
                difference.abs() <= noise
            }
        }
    };
    Ok(Outcome {
        expectation: expectation.clone(),
        met,
        found: found.mean,
        against,
        noise,
    })
}
