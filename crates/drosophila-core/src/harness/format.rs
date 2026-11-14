//! The harness file: JSON that says which neurons each channel drives or is read
//! from. The mapping taken from the literature is one such file; a random mapping
//! or an evolved one is another with the same shape.

use serde::{Deserialize, Serialize};

use super::HarnessError;
use crate::data::Selector;
use crate::data::container::{hex, sha256};

/// The version of the file format this code reads and writes.
pub const FORMAT: u32 = 1;

/// A group of neurons, named in one of two ways: a unit of the graph file's unit
/// table (`MN9@L`), or a selector on its neuron table. Never an identifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, rename = "where", skip_serializing_if = "Option::is_none")]
    pub selector: Option<Selector>,
    /// How many neurons this must match. The harness is refused if it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
}

/// How a sense entry acts on its neurons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    /// Random input events per second to each neuron, as the published model
    /// drives its inputs. The neurons lose their refractory period while driven.
    Rate,
    /// A held current, in the millivolts each neuron would settle at.
    Current,
}

/// Where an entry comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// A published account of what these neurons carry.
    Literature,
    /// Chosen by a person, without such an account.
    HandSet,
    /// Found by a search.
    Evolved,
    /// Drawn at random, as a control.
    Random,
}

/// One connection from a sensor channel to neurons. The neurons receive
/// `gain * value + offset`, at most `limit`, whenever `gain * value` is above zero,
/// and nothing otherwise. A negative gain therefore makes an entry answer to the
/// negative half of a signed channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SenseEntry {
    pub channel: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub element: String,
    pub target: Target,
    pub input: InputKind,
    pub gain: f64,
    /// Added whenever the value is above zero. A held current below the distance
    /// to threshold does nothing, so a current entry usually starts there.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset: f64,
    /// The most the neurons are given, whatever the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    pub provenance: Provenance,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

fn one() -> f64 {
    1.0
}

/// One group of neurons in a decoded value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub target: Target,
    #[serde(default = "one")]
    pub weight: f64,
    /// The firing rate above rest, in spikes per second per neuron, that counts as
    /// fully on.
    pub full_scale: f64,
}

/// The same group on the two sides of the body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub left: Target,
    pub right: Target,
    #[serde(default = "one")]
    pub weight: f64,
}

/// A group whose sustained firing turns a level negative: backwards walking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reverse {
    pub target: Target,
    /// The group must fire above this rate, in spikes per second per neuron,
    pub above: f64,
    /// for this long, in milliseconds, before the level is reversed.
    pub after: f64,
    /// The level is then minus this, times the rate over twice `above`, at most 1.
    pub scale: f64,
}

/// How an actuator value is read from neurons. Times are in milliseconds and rates
/// in spikes per second per neuron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum DecoderSpec {
    /// 0 to 1: the weighted sum of each group's smoothed rate above rest, as a
    /// fraction of its full scale.
    Level {
        terms: Vec<Term>,
        tau: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reverse: Option<Reverse>,
    },
    /// -1 to 1: left minus right. A baseline is subtracted, which starts at the
    /// calibrated rest and follows the difference over `recenter` seconds while
    /// the result is inside its range; at full scale it holds still. And the
    /// result fades as the pair falls silent, so that two silent neurons do not
    /// read as a turn.
    Difference {
        terms: Vec<Pair>,
        full_scale: f64,
        tau: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        recenter: Option<f64>,
    },
    /// 1 on the tick the group has fired `spikes` times within `window`, all its
    /// neurons pooled; then 0 for `refractory`.
    Event {
        target: Target,
        spikes: f64,
        window: f64,
        refractory: f64,
    },
    /// 0 or 1: a level with two thresholds and a minimum time between changes, so
    /// that it does not flicker.
    Switch {
        terms: Vec<Term>,
        tau: f64,
        on: f64,
        off: f64,
        dwell: f64,
    },
    /// The group's smoothed firing rate itself, in spikes per second per neuron.
    Rate { target: Target, tau: f64 },
}

/// One actuator value and how it is read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionEntry {
    pub channel: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub element: String,
    pub decoder: DecoderSpec,
    pub provenance: Provenance,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
}

/// A harness: sense entries and action entries for one dataset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Harness {
    pub format: u32,
    pub name: String,
    /// The dataset its targets are written for, for example `malecns-v1.0`.
    pub dataset: String,
    /// The version of the channel list it was written against.
    pub channels: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub about: String,
    pub senses: Vec<SenseEntry>,
    pub actions: Vec<ActionEntry>,
}

impl Harness {
    /// Reads a harness from its JSON text.
    pub fn from_json(json: &str) -> Result<Self, HarnessError> {
        let harness: Self =
            serde_json::from_str(json).map_err(|error| HarnessError::Format(error.to_string()))?;
        if harness.format != FORMAT {
            return Err(HarnessError::Format(format!(
                "format {}; this build reads format {FORMAT}",
                harness.format
            )));
        }
        if harness.channels > super::channels::VERSION {
            return Err(HarnessError::Format(format!(
                "written for channel list {}; this build has list {}",
                harness.channels,
                super::channels::VERSION
            )));
        }
        Ok(harness)
    }

    /// The harness as indented JSON with a final newline.
    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string_pretty(self).expect("a harness serialises");
        json.push('\n');
        json
    }

    /// A hash of the harness's content: the same for two files that say the same
    /// thing, whatever their spacing.
    pub fn id(&self) -> String {
        let compact = serde_json::to_vec(self).expect("a harness serialises");
        hex(&sha256(&compact))
    }
}
