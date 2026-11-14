//! A recording: everything that entered a fly, by tick, and enough about the fly
//! to know whether a replay is being made on the same thing.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::SimError;
use crate::harness::InputKind;
use crate::kernel::Model;

/// The version of the recording format this code reads and writes.
pub const FORMAT: u32 = 1;

/// The sensor values from one tick on, until the next frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub tick: u64,
    pub sensors: Vec<f64>,
}

/// Something other than sensor values that was done to the fly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    /// The decoders took their present rates as rest.
    Calibrate,
    /// An event actuator was suppressed for `ms`.
    Veto {
        channel: String,
        element: String,
        ms: f64,
    },
    /// Input was set on neurons directly, beside the harness.
    Drive {
        kind: InputKind,
        neurons: Vec<u32>,
        value: f64,
    },
}

/// Something done before the tick of this number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub tick: u64,
    pub what: What,
}

/// A run, from a fresh fly: its seed, what it ran on, every input by tick, and the
/// brain's state hash every so many ticks. Replaying it on the same graph, harness
/// and model reproduces those hashes exactly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recording {
    pub format: u32,
    /// The version of the crate that made it.
    pub made_by: String,
    pub seed: u64,
    /// The graph file's id, the harness's id, and the run condition.
    pub graph: String,
    pub harness: String,
    pub condition: String,
    /// The seed of the control graph, for the conditions that make one.
    pub control_seed: u64,
    /// The model's constants, by name.
    pub model: BTreeMap<String, f64>,
    pub kernel: String,
    /// 32 or 64: the width of the brain's state.
    pub precision: u32,
    /// The length of a tick in milliseconds.
    pub tick_ms: f64,
    /// How many ticks were run.
    pub ticks: u64,
    /// The sensor values, stored only at the ticks where they changed.
    pub frames: Vec<Frame>,
    pub marks: Vec<Mark>,
    /// A state hash after every this many ticks, and after the last.
    pub hash_every: u64,
    /// (ticks completed, the brain's state hash in hexadecimal).
    pub hashes: Vec<(u64, String)>,
}

/// A model's constants by name, for a recording's header.
pub(super) fn constants(model: &Model) -> BTreeMap<String, f64> {
    [
        ("dt", model.dt),
        ("v_rest", model.v_rest),
        ("v_reset", model.v_reset),
        ("v_threshold", model.v_threshold),
        ("tau_membrane", model.tau_membrane),
        ("tau_synapse", model.tau_synapse),
        ("refractory", model.refractory),
        ("delay", model.delay),
        ("weight", model.weight),
        ("input_weight", model.input_weight),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect()
}

pub(super) fn hex(hash: u64) -> String {
    format!("{hash:016x}")
}

impl Recording {
    /// Notes the sensor values of a tick, if they differ from the tick before.
    pub(super) fn push(&mut self, tick: u64, sensors: &[f64]) {
        let same = self
            .frames
            .last()
            .is_some_and(|frame| frame.sensors.as_slice() == sensors);
        if !same {
            self.frames.push(Frame {
                tick,
                sensors: sensors.to_vec(),
            });
        }
    }

    /// The recording as JSON with a final newline.
    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string(self).expect("a recording serialises");
        json.push('\n');
        json
    }

    /// Reads a recording from its JSON text.
    pub fn from_json(json: &str) -> Result<Self, SimError> {
        let recording: Self =
            serde_json::from_str(json).map_err(|error| SimError::Recording(error.to_string()))?;
        if recording.format != FORMAT {
            return Err(SimError::Recording(format!(
                "format {}; this build reads format {FORMAT}",
                recording.format
            )));
        }
        Ok(recording)
    }
}
