//! A variant of the fly: what is changed from the graph file and the published
//! model for one arm of an experiment.
//!
//! A variant is data. It can change the model's constants, the sign of any
//! group of neurons, the strength of the connections between any two groups,
//! and the wiring as a whole (a control condition); it can silence or mute neurons,
//! hold a rate or a current on them, or scale how strongly they respond; and it
//! can hold a value on a sense, so that a stimulus can be an arm. The first four
//! make a new graph in memory, in under a second for MaleCNS, with no file
//! built. The rest are set on each fly or each run.
//!
//! Neurons are always named by a selector on the graph file's neuron table:
//! `{"type": ["DNg103"]}`, `{"transmitter": ["histamine"]}`.
//!
//! A variant can extend others by name, and a preset is a variant with a name:
//! `settled` is the changes that preset makes to the published graph. So an
//! experiment can say "`settled`, but with this one addition left out" without
//! a graph file for it.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::data::container::{hex, sha256};
use crate::data::{GraphFile, Selector};
use crate::harness::{ActionEntry, Condition, Harness, InputKind, SenseEntry};
use crate::kernel::{GradedKind, Graph, Model, Real, Release};
use crate::sim::lamina::{CARTRIDGE_POTENTIAL, OUTER_PHOTORECEPTORS, PHOTOTRANSDUCTION};
use crate::sim::{Edit, Fly, Lamina, Light, Scenario, SimError};

/// The presets this crate carries, as JSON: each a variant of the published
/// graph and model.
const PRESETS: [&str; 4] = [
    include_str!("../../presets/shiu.json"),
    include_str!("../../presets/settled.json"),
    include_str!("../../presets/lineage.json"),
    include_str!("../../presets/vision.json"),
];

/// Gives a group of neurons one sign: every connection they make excites (1),
/// inhibits (-1) or is removed (0), whatever it did before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignRule {
    #[serde(rename = "where")]
    pub neurons: Selector,
    pub sign: i8,
}

/// Scales the connections from one group of neurons to another: the number of
/// contacts of each is multiplied by `scale` and rounded. 0 removes them, a
/// negative scale reverses their effect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdgeRule {
    pub from: Selector,
    pub to: Selector,
    pub scale: f64,
}

/// Scales every connection by a number looked up in a table, by a value of the
/// sending neuron and a value of the receiving one: a correction that differs
/// from one pair of cell types to the next, too long to write as rules.
///
/// The table is a text file of three columns with a tab between them, under the
/// header `from`, `to`, `scale` (a cell type's name can hold a comma). It is part
/// of the arm, so the arm names its digest and a file with another is refused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdgeTable {
    /// The file. A leading `~/` is the home folder.
    pub file: String,
    /// The first 16 hexadecimal digits of the file's SHA-256.
    pub digest: String,
    /// The column of the neuron table whose values the file's `from` holds.
    #[serde(default = "type_column")]
    pub from: String,
    /// The same for the file's `to`.
    #[serde(default = "type_column")]
    pub to: String,
    /// The scale of a connection the table does not list.
    #[serde(default = "one")]
    pub otherwise: f64,
    /// Every count is multiplied by this as well, before it is rounded, so that
    /// a count of one or two keeps its fraction. Divide the model's `weight` by
    /// the same number in the same variant.
    #[serde(default = "one")]
    pub finer: f64,
}

fn type_column() -> String {
    "type".to_owned()
}

fn one() -> f64 {
    1.0
}

/// Holds an input on a group of neurons: random events at a rate, per second,
/// or a current, in the millivolts each neuron would settle at.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    #[serde(rename = "where")]
    pub neurons: Selector,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<f64>,
}

/// Scales how strongly a group of neurons responds to what reaches them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gain {
    #[serde(rename = "where")]
    pub neurons: Selector,
    pub gain: f64,
}

/// Sets the membrane time constant (ms) for a group of neurons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TauRule {
    #[serde(rename = "where")]
    pub neurons: Selector,
    pub tau_ms: f64,
}

/// Marks a group of neurons as conductance-based with reversal potentials
/// relative to `v_rest` in millivolts (`e_exc > 0`, `e_inh < 0`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConductanceRule {
    #[serde(rename = "where")]
    pub neurons: Selector,
    pub e_exc: f64,
    pub e_inh: f64,
}

/// Sets the leak reversal potential offset relative to `v_rest` in millivolts
/// for a group of neurons (`v_leak = 0.0` restores the model default).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeakRule {
    #[serde(rename = "where")]
    pub neurons: Selector,
    pub mv: f64,
}

/// A change to the harness: to what a sense reaches, or to what an action is
/// read from. An edit that matches no entry is refused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum HarnessEdit {
    /// Takes out every entry, sense or action, of a channel, or of one element
    /// of it.
    Remove {
        channel: String,
        #[serde(default)]
        element: Option<String>,
    },
    /// Multiplies the gain of the sense entries of a channel, or of one element
    /// of it. An entry's offset and limit are left as they are.
    Scale {
        channel: String,
        #[serde(default)]
        element: Option<String>,
        by: f64,
    },
    /// Points the sense entries of a channel, or of one element of it, at other
    /// neurons.
    Aim {
        channel: String,
        #[serde(default)]
        element: Option<String>,
        #[serde(rename = "where")]
        neurons: Selector,
    },
    /// Adds a sense entry, written as in a harness file.
    AddSense(SenseEntry),
    /// Adds an action entry, written as in a harness file.
    AddAction(ActionEntry),
}

/// Lays a JSON merge patch over a value: an object in the patch is laid over
/// the object it meets key by key, `null` removes a key, and anything else
/// replaces what was there (a list is replaced whole).
fn lay(target: &mut serde_json::Value, patch: &serde_json::Value) {
    let serde_json::Value::Object(changes) = patch else {
        *target = patch.clone();
        return;
    };
    if !target.is_object() {
        *target = serde_json::Value::Object(serde_json::Map::new());
    }
    let object = target.as_object_mut().expect("made an object above");
    for (key, change) in changes {
        if change.is_null() {
            object.remove(key);
        } else {
            lay(
                object.entry(key.clone()).or_insert(serde_json::Value::Null),
                change,
            );
        }
    }
}

/// One arm of an experiment. See the module's documentation. Everything is
/// optional: an empty variant is the graph file and the published model.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Variant {
    pub name: String,
    /// What it is for, in words.
    pub about: String,
    /// Variants this one starts from, by name, applied in order before its own
    /// changes: presets, or variants earlier in the same experiment.
    pub extends: Vec<String>,
    /// Constants of the model, by name ([`Model::NAMES`]), and of graded
    /// release ([`Release::NAMES`]).
    pub model: BTreeMap<String, f64>,
    /// Applied in order, so a later rule overrides an earlier one for the
    /// neurons both name.
    pub signs: Vec<SignRule>,
    /// Applied in order, after the signs.
    pub edges: Vec<EdgeRule>,
    /// Applied after the rules above, to every connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge_table: Option<EdgeTable>,
    /// A control condition by name (`rewired`, `sides_crossed`, ...), applied
    /// to the graph after the changes above, with `control_seed`.
    pub condition: Option<String>,
    pub control_seed: u64,
    /// Neurons taken out: they hear no other neuron and no neuron hears them,
    /// as when a published model silences a neuron by setting its connections
    /// in and out to zero. They do not fire unless an input is held on them.
    pub silence: Vec<Selector>,
    /// Neurons whose spikes reach no one, but which still fire. For asking
    /// what a neuron's output does without changing what a decoder reads of it.
    pub mute: Vec<Selector>,
    /// Inputs held for the whole run.
    pub hold: Vec<Hold>,
    pub gain: Vec<Gain>,
    /// Neurons that do not spike: they release tonically by their voltage,
    /// all the time (`vault/design/graded neurons.md`). Applied after
    /// `graded_rectified`, so a neuron matching both is tonic. In no preset.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub graded: Vec<Selector>,
    /// Neurons that do not spike and half-wave rectify at release: zero at
    /// rest, releasing only when depolarised above their baseline
    /// (`vault/design/rectified graded release.md`). Applied before `graded`.
    /// In no preset.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub graded_rectified: Vec<Selector>,
    /// Per-neuron membrane time constants in ms, applied in order
    /// (`vault/design/shunting and cell kinetics.md`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tau_membrane: Vec<TauRule>,
    /// Per-neuron graded release adaptation time constants in ms (`0.0` =
    /// sustained / non-adapting), applied in order
    /// (`vault/design/shunting and cell kinetics.md`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub release_adapt: Vec<TauRule>,
    /// Per-neuron conductance-based shunting reversal potentials relative to
    /// `v_rest` in mV, applied in order (`vault/design/shunting and cell kinetics.md`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conductance: Vec<ConductanceRule>,
    /// Per-neuron leak reversal potential offsets relative to `v_rest` in mV,
    /// applied in order (`vault/design/shunting and cell kinetics.md`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub v_leak: Vec<LeakRule>,
    /// Stand-ins the fly is given, by name: parts of the fly the dataset lacks,
    /// each declared in `vault/record/deviations.md`. `outer photoreceptors` is
    /// the one there is (`vault/design/outer photoreceptors.md`). In no preset.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stand_ins: Vec<String>,
    /// Light held on columns of the eye for the whole run, as a current on
    /// their photoreceptors: an experimenter's input, as a held current is.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub light: Vec<Light>,
    /// Sensor values held for the whole run, by name: `walk_drive`,
    /// `taste_labellum.sugar`. A stimulus as an arm of the experiment.
    pub sensors: BTreeMap<String, f64>,
    /// Changes to the harness, made in order.
    pub harness: Vec<HarnessEdit>,
    /// For an experiment in a world: things put in, taken out or moved before
    /// the run starts, in order.
    pub things: Vec<Edit>,
    /// For an experiment in a world: anything else about the scenario, as a
    /// JSON merge patch laid over the scenario file. `{"tether": "fixed"}`,
    /// `{"world": {"arena": {"radius": 80.0}}}`. A list is replaced whole.
    pub scenario: Option<serde_json::Value>,
}

/// An edge table laid against a file's neurons: for each neuron the number of
/// its value in the table, or `u32::MAX` if the table has no such value.
struct Scales {
    from: Vec<u32>,
    to: Vec<u32>,
    pairs: std::collections::HashMap<(u32, u32), f64>,
    otherwise: f64,
}

impl Scales {
    fn scale(&self, source: usize, target: usize) -> f64 {
        self.pairs
            .get(&(self.from[source], self.to[target]))
            .copied()
            .unwrap_or(self.otherwise)
    }
}

fn wrong(message: String) -> SimError {
    SimError::World(message)
}

impl Variant {
    /// The name that stands for the most recent preset, whichever that is.
    pub const LATEST: &'static str = "latest";

    /// The preset `latest` points to now. It moves when a newer preset is
    /// added, so nothing that is kept (a report, a recording) holds `latest`:
    /// it holds the name this gives.
    pub const LATEST_IS: &'static str = "vision";

    /// A preset's own name: what `latest` points to, and any other name as it is.
    pub fn fixed(name: &str) -> &str {
        if name == Self::LATEST {
            Self::LATEST_IS
        } else {
            name
        }
    }

    /// A preset this crate carries, by name. `latest` gives the most recent one,
    /// under its own name.
    pub fn preset(name: &str) -> Option<Self> {
        let name = Self::fixed(name);
        Self::presets()
            .into_iter()
            .find(|preset| preset.name == name)
    }

    /// Every preset this crate carries.
    pub fn presets() -> Vec<Self> {
        PRESETS
            .iter()
            .map(|json| serde_json::from_str(json).expect("the presets in the crate are valid"))
            .collect()
    }

    pub fn from_json(json: &str) -> Result<Self, SimError> {
        serde_json::from_str(json).map_err(|error| wrong(format!("variant: {error}")))
    }

    /// This variant with everything it extends folded in. `known` is where the
    /// names are looked up; the presets are always known.
    ///
    /// The variants it extends, and theirs, are put in one line: each before
    /// whatever extends it, in the order they are named, and each once however
    /// many ways lead to it. Their changes are then made in that order, so that
    /// a later one overrides an earlier one, and two variants that share a
    /// base can be combined without the base undoing what the first changed.
    pub fn resolved(&self, known: &[Self]) -> Result<Self, SimError> {
        let mut line = Vec::new();
        self.line_up(known, &mut line, 0)?;
        let mut out = Self {
            name: self.name.clone(),
            about: self.about.clone(),
            ..Self::default()
        };
        for variant in &line {
            out.fold(variant);
        }
        out.fold(self);
        Ok(out)
    }

    /// Adds what this variant extends to the line, each ancestor before its
    /// descendants and none twice.
    fn line_up(&self, known: &[Self], line: &mut Vec<Self>, depth: usize) -> Result<(), SimError> {
        if depth > 16 {
            return Err(wrong(format!(
                "variant {}: `extends` goes round in a circle",
                self.name
            )));
        }
        for name in &self.extends {
            if line.iter().any(|seen| &seen.name == name) {
                continue;
            }
            let parent = known
                .iter()
                .find(|variant| &variant.name == name)
                .cloned()
                .or_else(|| Self::preset(name))
                .ok_or_else(|| {
                    wrong(format!(
                        "variant {}: nothing called {name} to extend",
                        self.name
                    ))
                })?;
            parent.line_up(known, line, depth + 1)?;
            if !line.iter().any(|seen| seen.name == parent.name) {
                line.push(parent);
            }
        }
        Ok(())
    }

    /// Adds another variant's changes after this one's.
    fn fold(&mut self, other: &Self) {
        self.model.extend(
            other
                .model
                .iter()
                .map(|(name, value)| (name.clone(), *value)),
        );
        self.signs.extend(other.signs.iter().cloned());
        self.edges.extend(other.edges.iter().cloned());
        if other.edge_table.is_some() {
            self.edge_table.clone_from(&other.edge_table);
        }
        if other.condition.is_some() {
            self.condition.clone_from(&other.condition);
            self.control_seed = other.control_seed;
        }
        self.silence.extend(other.silence.iter().cloned());
        self.mute.extend(other.mute.iter().cloned());
        self.hold.extend(other.hold.iter().cloned());
        self.gain.extend(other.gain.iter().cloned());
        self.graded.extend(other.graded.iter().cloned());
        self.graded_rectified
            .extend(other.graded_rectified.iter().cloned());
        self.tau_membrane.extend(other.tau_membrane.iter().cloned());
        self.release_adapt
            .extend(other.release_adapt.iter().cloned());
        self.conductance.extend(other.conductance.iter().cloned());
        self.v_leak.extend(other.v_leak.iter().cloned());
        for name in &other.stand_ins {
            if !self.stand_ins.contains(name) {
                self.stand_ins.push(name.clone());
            }
        }
        self.light.extend(other.light.iter().cloned());
        self.sensors.extend(
            other
                .sensors
                .iter()
                .map(|(name, value)| (name.clone(), *value)),
        );
        self.harness.extend(other.harness.iter().cloned());
        self.things.extend(other.things.iter().cloned());
        if let Some(patch) = &other.scenario {
            lay(self.scenario.get_or_insert(serde_json::Value::Null), patch);
        }
    }

    /// Whether the variant changes nothing.
    pub fn is_plain(&self) -> bool {
        self.model.is_empty()
            && self.signs.is_empty()
            && self.edges.is_empty()
            && self.edge_table.is_none()
            && self.condition.is_none()
            && self.silence.is_empty()
            && self.mute.is_empty()
            && self.hold.is_empty()
            && self.gain.is_empty()
            && self.graded.is_empty()
            && self.graded_rectified.is_empty()
            && self.tau_membrane.is_empty()
            && self.release_adapt.is_empty()
            && self.conductance.is_empty()
            && self.v_leak.is_empty()
            && self.stand_ins.is_empty()
            && self.light.is_empty()
            && self.sensors.is_empty()
            && self.harness.is_empty()
            && self.things.is_empty()
            && self.scenario.is_none()
    }

    /// A short name for what the variant changes: the same for two variants that
    /// change the same things, whatever they are called. Empty for one that
    /// changes nothing. A resolved variant should be asked.
    pub fn tag(&self) -> String {
        if self.is_plain() {
            return String::new();
        }
        let changes = Self {
            name: String::new(),
            about: String::new(),
            extends: Vec::new(),
            ..self.clone()
        };
        let json = serde_json::to_vec(&changes).expect("a variant is plain data");
        hex(&sha256(&json))[..16].to_owned()
    }

    /// What the variant changes, in words, one line for each change.
    pub fn changes(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (name, value) in &self.model {
            out.push(format!("model: {name} = {value}"));
        }
        for rule in &self.signs {
            let effect = match rule.sign.signum() {
                1 => "excite",
                -1 => "inhibit",
                _ => "have no effect",
            };
            out.push(format!("neurons {} {effect}", rule.neurons.to_json()));
        }
        for rule in &self.edges {
            out.push(format!(
                "connections from {} to {} scaled by {}",
                rule.from.to_json(),
                rule.to.to_json(),
                rule.scale
            ));
        }
        if let Some(table) = &self.edge_table {
            out.push(format!(
                "connections scaled by the table {} ({}), by {} and {}; {} where it lists none; counts times {}",
                table.file, table.digest, table.from, table.to, table.otherwise, table.finer
            ));
        }
        if let Some(condition) = &self.condition {
            out.push(format!(
                "condition: {condition}, control seed {}",
                self.control_seed
            ));
        }
        for neurons in &self.silence {
            out.push(format!("silenced: {}", neurons.to_json()));
        }
        for neurons in &self.mute {
            out.push(format!("muted: {}", neurons.to_json()));
        }
        for hold in &self.hold {
            if let Some(rate) = hold.rate {
                out.push(format!(
                    "held at {rate} events per second: {}",
                    hold.neurons.to_json()
                ));
            }
            if let Some(current) = hold.current {
                out.push(format!(
                    "held at a current of {current} mV: {}",
                    hold.neurons.to_json()
                ));
            }
        }
        for gain in &self.gain {
            out.push(format!("gain {}: {}", gain.gain, gain.neurons.to_json()));
        }
        for selector in &self.graded {
            out.push(format!(
                "neurons {} do not spike and release by their voltage",
                selector.to_json()
            ));
        }
        for selector in &self.graded_rectified {
            out.push(format!(
                "neurons {} do not spike and release only above their baseline (rectified)",
                selector.to_json()
            ));
        }
        for rule in &self.tau_membrane {
            out.push(format!(
                "tau_membrane {} ms: {}",
                rule.tau_ms,
                rule.neurons.to_json()
            ));
        }
        for rule in &self.release_adapt {
            out.push(format!(
                "release_adapt {} ms: {}",
                rule.tau_ms,
                rule.neurons.to_json()
            ));
        }
        for rule in &self.conductance {
            out.push(format!(
                "conductance (e_exc = {} mV, e_inh = {} mV): {}",
                rule.e_exc,
                rule.e_inh,
                rule.neurons.to_json()
            ));
        }
        for rule in &self.v_leak {
            out.push(format!("v_leak {} mV: {}", rule.mv, rule.neurons.to_json()));
        }
        for name in &self.stand_ins {
            out.push(format!("stand-in: {name}"));
        }
        for light in &self.light {
            let list = |names: &Option<Vec<String>>, all: &str| {
                names
                    .as_ref()
                    .map_or_else(|| all.to_owned(), |names| names.join(", "))
            };
            let timing = match (light.from, light.until) {
                (None, None) => String::new(),
                (Some(from), None) => format!(" from {from} s"),
                (None, Some(until)) => format!(" until {until} s"),
                (Some(from), Some(until)) => format!(" from {from} to {until} s"),
            };
            out.push(format!(
                "light, a current of {} mV on the photoreceptors of columns {} on side {}{timing}",
                light.current,
                list(&light.columns, "all"),
                list(&light.side, "L and R")
            ));
        }
        for (name, value) in &self.sensors {
            out.push(format!("sense held: {name} = {value}"));
        }
        for edit in &self.harness {
            let of = |channel: &str, element: &Option<String>| match element {
                Some(element) => format!("{channel}.{element}"),
                None => channel.to_owned(),
            };
            out.push(match edit {
                HarnessEdit::Remove { channel, element } => {
                    format!("harness: {} removed", of(channel, element))
                }
                HarnessEdit::Scale {
                    channel,
                    element,
                    by,
                } => format!("harness: gain of {} times {by}", of(channel, element)),
                HarnessEdit::Aim {
                    channel,
                    element,
                    neurons,
                } => format!(
                    "harness: {} aimed at {}",
                    of(channel, element),
                    neurons.to_json()
                ),
                HarnessEdit::AddSense(entry) => format!(
                    "harness: sense added, {}",
                    of(
                        &entry.channel,
                        &Some(entry.element.clone()).filter(|e| !e.is_empty())
                    )
                ),
                HarnessEdit::AddAction(entry) => format!(
                    "harness: action added, {}",
                    of(
                        &entry.channel,
                        &Some(entry.element.clone()).filter(|e| !e.is_empty())
                    )
                ),
            });
        }
        for edit in &self.things {
            out.push(match edit {
                Edit::Add(thing) => format!("world: {} put in", thing.name),
                Edit::Remove(name) => format!("world: {name} taken out"),
                Edit::Place { name, .. } => format!("world: {name} moved"),
            });
        }
        if let Some(patch) = &self.scenario {
            out.push(format!("scenario: {patch}"));
        }
        out
    }

    /// The harness the variant runs under: `base` with the variant's changes
    /// made.
    pub fn harness(&self, base: &Harness) -> Result<Harness, SimError> {
        let mut harness = base.clone();
        for edit in &self.harness {
            let hits = |channel: &str, element: &Option<String>, on: &str, of: &str| {
                on == channel && element.as_deref().is_none_or(|element| element == of)
            };
            let none = |channel: &str, element: &Option<String>| {
                wrong(format!(
                    "variant {}: the harness has no entry for {channel}{}",
                    self.name,
                    element
                        .as_deref()
                        .map_or_else(String::new, |element| format!(".{element}"))
                ))
            };
            match edit {
                HarnessEdit::Remove { channel, element } => {
                    let before = harness.senses.len() + harness.actions.len();
                    harness
                        .senses
                        .retain(|entry| !hits(channel, element, &entry.channel, &entry.element));
                    harness
                        .actions
                        .retain(|entry| !hits(channel, element, &entry.channel, &entry.element));
                    if harness.senses.len() + harness.actions.len() == before {
                        return Err(none(channel, element));
                    }
                }
                HarnessEdit::Scale {
                    channel,
                    element,
                    by,
                } => {
                    if !by.is_finite() {
                        return Err(wrong(format!(
                            "variant {}: a scale of {by} is not a number",
                            self.name
                        )));
                    }
                    let mut found = false;
                    for entry in &mut harness.senses {
                        if hits(channel, element, &entry.channel, &entry.element) {
                            entry.gain *= by;
                            found = true;
                        }
                    }
                    if !found {
                        return Err(none(channel, element));
                    }
                }
                HarnessEdit::Aim {
                    channel,
                    element,
                    neurons,
                } => {
                    let mut found = false;
                    for entry in &mut harness.senses {
                        if hits(channel, element, &entry.channel, &entry.element) {
                            entry.target.unit = None;
                            entry.target.selector = Some(neurons.clone());
                            // The number of neurons the entry was written for
                            // no longer applies.
                            entry.target.count = None;
                            found = true;
                        }
                    }
                    if !found {
                        return Err(none(channel, element));
                    }
                }
                HarnessEdit::AddSense(entry) => harness.senses.push(entry.clone()),
                HarnessEdit::AddAction(entry) => harness.actions.push(entry.clone()),
            }
        }
        Ok(harness)
    }

    /// The scenario the variant runs in: `base` with the variant's patch laid
    /// over it, its things put in, taken out or moved, and its held sensor
    /// values added to the inputs the run holds.
    pub fn scenario(&self, base: &Scenario) -> Result<Scenario, SimError> {
        let mut scenario = base.clone();
        if let Some(patch) = &self.scenario {
            let broken = |error: serde_json::Error| {
                wrong(format!("variant {}: scenario: {error}", self.name))
            };
            let mut value = serde_json::to_value(&scenario).map_err(broken)?;
            lay(&mut value, patch);
            scenario = serde_json::from_value(value).map_err(broken)?;
        }
        for edit in &self.things {
            scenario.world.apply(edit)?;
        }
        scenario.inputs.extend(
            self.sensors
                .iter()
                .map(|(name, value)| (name.clone(), *value)),
        );
        Ok(scenario)
    }

    /// Whether the variant changes anything that only a world has.
    pub fn needs_a_world(&self) -> bool {
        !self.things.is_empty() || self.scenario.is_some()
    }

    /// The model the variant runs: `base` with the variant's constants set.
    pub fn model(&self, base: Model) -> Result<Model, SimError> {
        let mut model = base;
        for (name, value) in &self.model {
            if Release::NAMES.contains(&name.as_str()) {
                continue;
            }
            model.set(name, *value).ok_or_else(|| {
                wrong(format!(
                    "variant {}: the model has no constant {name}; it has {:?} and {:?}",
                    self.name,
                    Model::NAMES,
                    Release::NAMES
                ))
            })?;
        }
        Ok(model)
    }

    /// The constants the variant's graded neurons release by: the proposed
    /// ones with the variant's set.
    pub fn release(&self) -> Release {
        let mut release = Release::proposed();
        for (name, value) in &self.model {
            // A name that is not one of these is the model's own.
            let _ = release.set(name, *value);
        }
        release
    }

    /// The control condition the variant runs under.
    pub fn condition(&self) -> Result<Condition, SimError> {
        match &self.condition {
            None => Ok(Condition::Intact),
            Some(name) => Condition::parse(name)
                .ok_or_else(|| wrong(format!("variant {}: no condition called {name}", self.name))),
        }
    }

    /// The rows of the file's neuron table a selector picks. A selector that
    /// picks nothing is refused: it is nearly always a misspelt name.
    fn rows(&self, file: &GraphFile, selector: &Selector) -> Result<Vec<u32>, SimError> {
        let rows = file
            .neurons()
            .select(selector)
            .map_err(|error| wrong(format!("variant {}: {error}", self.name)))?;
        if rows.is_empty() {
            return Err(wrong(format!(
                "variant {}: {} picks no neuron",
                self.name,
                selector.to_json()
            )));
        }
        Ok(rows)
    }

    /// The graph the variant runs on: the file's, with the variant's signs and
    /// connection changes made. The control condition is not applied here; the
    /// fly applies it. Returns the file's own graph, shared, if nothing changes.
    pub fn graph(&self, file: &GraphFile) -> Result<Arc<Graph>, SimError> {
        let base = file.graph();
        if self.signs.is_empty() && self.edges.is_empty() && self.edge_table.is_none() {
            return Ok(Arc::clone(base));
        }
        let neurons = base.neuron_count();
        let mut sign: Vec<Option<i8>> = vec![None; neurons];
        for rule in &self.signs {
            for row in self.rows(file, &rule.neurons)? {
                sign[row as usize] = Some(rule.sign.signum());
            }
        }
        // Per edge rule: which neurons it is from, which it is to, its scale.
        let mut rules = Vec::with_capacity(self.edges.len());
        for rule in &self.edges {
            if !rule.scale.is_finite() {
                return Err(wrong(format!(
                    "variant {}: a scale of {} is not a number",
                    self.name, rule.scale
                )));
            }
            let mut from = vec![false; neurons];
            let mut to = vec![false; neurons];
            for row in self.rows(file, &rule.from)? {
                from[row as usize] = true;
            }
            for row in self.rows(file, &rule.to)? {
                to[row as usize] = true;
            }
            rules.push((from, to, rule.scale));
        }

        let table = match &self.edge_table {
            Some(table) => Some(self.scales(file, table)?),
            None => None,
        };

        let mut row_ptr = Vec::with_capacity(neurons + 1);
        let mut targets = Vec::with_capacity(base.edge_count());
        let mut counts = Vec::with_capacity(base.edge_count());
        row_ptr.push(0_u32);
        for source in 0..neurons {
            let (out, contacts) = base.out_edges(source as u32);
            for (&target, &count) in out.iter().zip(contacts) {
                let mut count = match sign[source] {
                    Some(sign) => i32::from(count.unsigned_abs()) * i32::from(sign),
                    None => i32::from(count),
                };
                for (from, to, scale) in &rules {
                    if from[source] && to[target as usize] {
                        count = (f64::from(count) * scale).round() as i32;
                    }
                }
                if let Some(table) = &table {
                    count =
                        (f64::from(count) * table.scale(source, target as usize)).round() as i32;
                }
                let count = count.clamp(-i32::from(i16::MAX), i32::from(i16::MAX)) as i16;
                if count != 0 {
                    targets.push(target);
                    counts.push(count);
                }
            }
            row_ptr.push(targets.len() as u32);
        }
        let graph = Graph::from_parts(row_ptr, targets, counts)
            .map_err(|error| wrong(format!("variant {}: {error}", self.name)))?;
        Ok(Arc::new(graph))
    }

    /// Reads an edge table and lays it against the file's neurons.
    fn scales(&self, file: &GraphFile, table: &EdgeTable) -> Result<Scales, SimError> {
        let refuse = |what: String| wrong(format!("variant {}: {what}", self.name));
        if !(table.otherwise.is_finite() && table.finer.is_finite() && table.finer > 0.0) {
            return Err(refuse(format!(
                "the table's `otherwise` ({}) and `finer` ({}) must be numbers, `finer` above zero",
                table.otherwise, table.finer
            )));
        }
        let path = match (table.file.strip_prefix("~/"), std::env::var_os("HOME")) {
            (Some(rest), Some(home)) => std::path::Path::new(&home).join(rest),
            _ => std::path::PathBuf::from(&table.file),
        };
        let bytes = std::fs::read(&path)
            .map_err(|error| refuse(format!("cannot read {}: {error}", path.display())))?;
        let digest = hex(&sha256(&bytes));
        if !digest.starts_with(&table.digest) || table.digest.len() < 16 {
            return Err(refuse(format!(
                "{} has the digest {}, and the variant names {}",
                path.display(),
                &digest[..16],
                table.digest
            )));
        }
        let text = String::from_utf8(bytes)
            .map_err(|_| refuse(format!("{} is not text", path.display())))?;
        let mut lines = text.lines();
        if lines.next().map(str::trim_end) != Some("from\tto\tscale") {
            return Err(refuse(format!(
                "{} must begin with the line `from`, `to`, `scale`, with tabs between",
                path.display()
            )));
        }
        let mut names_from: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
        let mut names_to: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
        let mut pairs = std::collections::HashMap::new();
        for (number, line) in lines.enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let mut cells = line.split('\t');
            let (from, to, scale) = (cells.next(), cells.next(), cells.next());
            let scale = scale
                .and_then(|cell| cell.trim().parse::<f64>().ok())
                .filter(|scale| scale.is_finite());
            let (Some(from), Some(to), Some(scale), None) = (from, to, scale, cells.next()) else {
                return Err(refuse(format!(
                    "{}, line {}: not three columns with a number in the third",
                    path.display(),
                    number + 2
                )));
            };
            let next = names_from.len() as u32;
            let from = *names_from.entry(from).or_insert(next);
            let next = names_to.len() as u32;
            let to = *names_to.entry(to).or_insert(next);
            pairs.insert((from, to), scale * table.finer);
        }
        let ids = |column: &str, names: &std::collections::HashMap<&str, u32>| {
            let values = file
                .neurons()
                .strings(column)
                .map_err(|error| refuse(error.to_string()))?;
            Ok::<_, SimError>(
                values
                    .iter()
                    .map(|value| {
                        value
                            .and_then(|value| names.get(value).copied())
                            .unwrap_or(u32::MAX)
                    })
                    .collect::<Vec<u32>>(),
            )
        };
        let from = ids(&table.from, &names_from)?;
        let to = ids(&table.to, &names_to)?;
        if !from.iter().any(|&id| id != u32::MAX) || !to.iter().any(|&id| id != u32::MAX) {
            return Err(refuse(format!(
                "{} names no value of {} or of {} that a neuron has",
                path.display(),
                table.from,
                table.to
            )));
        }
        Ok(Scales {
            from,
            to,
            pairs,
            otherwise: table.otherwise * table.finer,
        })
    }

    /// Sets on a fly what the variant sets per fly: silenced neurons, held
    /// inputs, gains and graded neurons. A reset removes held inputs, so call
    /// this after one.
    pub fn apply<R: Real>(&self, fly: &mut Fly<R>, file: &GraphFile) -> Result<(), SimError> {
        for gain in &self.gain {
            for row in self.rows(file, &gain.neurons)? {
                fly.brain_mut().set_gain(row, gain.gain)?;
            }
        }
        for selector in &self.silence {
            for row in self.rows(file, selector)? {
                fly.brain_mut().set_silenced(row, true)?;
                fly.brain_mut().set_gain(row, 0.0)?;
            }
        }
        for selector in &self.mute {
            for row in self.rows(file, selector)? {
                fly.brain_mut().set_silenced(row, true)?;
            }
        }
        for hold in &self.hold {
            hold.apply(fly, &self.rows(file, &hold.neurons)?, true)?;
        }
        if !self.graded.is_empty() || !self.graded_rectified.is_empty() {
            // The constants cannot be set under a graded neuron, and after a
            // reset the fly has them already.
            let release = self.release();
            if fly.brain().release() != release {
                fly.brain_mut().set_release(release)?;
            }
            for selector in &self.graded_rectified {
                for row in self.rows(file, selector)? {
                    fly.brain_mut()
                        .set_graded_kind(row, GradedKind::Rectified)?;
                }
            }
            for selector in &self.graded {
                for row in self.rows(file, selector)? {
                    fly.brain_mut().set_graded_kind(row, GradedKind::Tonic)?;
                }
            }
        }
        for rule in &self.tau_membrane {
            for row in self.rows(file, &rule.neurons)? {
                fly.brain_mut().set_tau_membrane(row, rule.tau_ms)?;
            }
        }
        for rule in &self.release_adapt {
            for row in self.rows(file, &rule.neurons)? {
                fly.brain_mut().set_release_adapt(row, rule.tau_ms)?;
            }
        }
        for rule in &self.conductance {
            for row in self.rows(file, &rule.neurons)? {
                fly.brain_mut()
                    .set_conductance(row, rule.e_exc, rule.e_inh)?;
            }
        }
        for rule in &self.v_leak {
            for row in self.rows(file, &rule.neurons)? {
                fly.brain_mut().set_v_leak(row, rule.mv)?;
            }
        }
        if let Some(unknown) = self.stand_ins.iter().find(|name| {
            !matches!(
                name.as_str(),
                OUTER_PHOTORECEPTORS | CARTRIDGE_POTENTIAL | PHOTOTRANSDUCTION
            )
        }) {
            return Err(wrong(format!(
                "variant {}: no stand-in called {unknown}; there are {OUTER_PHOTORECEPTORS}, {CARTRIDGE_POTENTIAL} and {PHOTOTRANSDUCTION}",
                self.name
            )));
        }
        let has_outer = self
            .stand_ins
            .iter()
            .any(|name| name == OUTER_PHOTORECEPTORS);
        let has_fp = self
            .stand_ins
            .iter()
            .any(|name| name == CARTRIDGE_POTENTIAL);
        let has_photo = self.stand_ins.iter().any(|name| name == PHOTOTRANSDUCTION);
        if has_outer || has_fp || has_photo || !self.light.is_empty() {
            let graph = Arc::clone(fly.brain().network().graph());
            let lamina = Lamina::of(file, &graph)?;
            if has_outer || has_fp {
                // Release constants cannot be set once senders or field pools exist.
                let release = self.release();
                if fly.brain().release() != release {
                    fly.brain_mut().set_release(release)?;
                }
            }
            let senders = if has_outer {
                Some(lamina.install(fly.brain_mut())?)
            } else {
                None
            };
            if has_fp {
                lamina.install_cartridge_potential(fly.brain_mut(), senders.as_deref())?;
            }
            if has_photo {
                let photo = lamina.phototransduction(fly.layout(), senders.as_deref());
                fly.set_phototransduction(Some(photo))?;
            }
            for light in &self.light {
                if light.is_timed() {
                    lamina.light_targets(light, senders.as_deref())?;
                } else {
                    lamina.light(fly, light, senders.as_deref())?;
                }
            }
        }
        Ok(())
    }
}

impl Hold {
    /// Puts the hold on these neurons of a fly, or takes it off.
    pub(crate) fn apply<R: Real>(
        &self,
        fly: &mut Fly<R>,
        rows: &[u32],
        on: bool,
    ) -> Result<(), SimError> {
        if self.rate.is_none() && self.current.is_none() {
            return Err(wrong(format!(
                "a hold on {} gives neither a rate nor a current",
                self.neurons.to_json()
            )));
        }
        if let Some(rate) = self.rate {
            fly.drive(InputKind::Rate, rows, if on { rate } else { 0.0 })?;
        }
        if let Some(current) = self.current {
            fly.drive(InputKind::Current, rows, if on { current } else { 0.0 })?;
        }
        Ok(())
    }
}
