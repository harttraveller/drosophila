//! Bindings for the harness: the channel list, control graphs, and a rig that runs
//! a harness on one fly of a population.

use std::sync::Arc;

use drosophila_core::harness::{self, Condition, Direction, Harness, HarnessError, Layout};
use pyo3::exceptions::{PyIndexError, PyValueError};
use pyo3::prelude::*;

use crate::brain::{Graph, Population, Width, fly_mut_of, fly_of};
use crate::each;

fn to_python(error: HarnessError) -> PyErr {
    match error {
        HarnessError::Kernel(drosophila_core::kernel::KernelError::NeuronOutOfRange { .. }) => {
            PyIndexError::new_err(error.to_string())
        }
        other => PyValueError::new_err(other.to_string()),
    }
}

pub(crate) fn condition_of(name: &str) -> PyResult<Condition> {
    Condition::parse(name).ok_or_else(|| {
        let known: Vec<&str> = Condition::ALL.iter().map(|c| c.name()).collect();
        PyValueError::new_err(format!(
            "unknown condition '{name}'; known: {}",
            known.join(", ")
        ))
    })
}

/// The names of the run conditions: what a run can be a control for.
#[pyfunction]
pub fn conditions() -> Vec<&'static str> {
    Condition::ALL.iter().map(|c| c.name()).collect()
}

/// One channel as Python sees it: name, direction, element labels, unit, lowest
/// value, highest value, whether it is an event.
type ChannelRow = (String, &'static str, Vec<String>, String, f64, f64, bool);

/// The channel list: for every channel its name, direction (`sensor` or
/// `actuator`), element labels, unit, lowest and highest value, and whether it is
/// an event. A channel's position in the list is its index.
#[pyfunction]
pub fn channels() -> Vec<ChannelRow> {
    harness::channels::channels()
        .into_iter()
        .map(|channel| {
            let direction = match channel.direction {
                Direction::Sensor => "sensor",
                Direction::Actuator => "actuator",
            };
            (
                channel.name.to_owned(),
                direction,
                channel.elements,
                channel.unit.to_owned(),
                channel.low,
                channel.high,
                channel.event,
            )
        })
        .collect()
}

/// The version of the channel list.
#[pyfunction]
pub fn channels_version() -> u32 {
    harness::channels::VERSION
}

/// The name of every sensor value a body supplies each tick, in order
/// (`flow_yaw.left`), then of every actuator value a brain returns.
#[pyfunction]
pub fn channel_values() -> (Vec<String>, Vec<String>) {
    let layout = Layout::new();
    (
        layout.names(Direction::Sensor),
        layout.names(Direction::Actuator),
    )
}

/// The graph a run under a condition uses: a control made from `graph` with
/// `seed`, or `graph` itself for a condition that leaves the network alone.
#[pyfunction]
pub fn control_graph(py: Python<'_>, graph: &Graph, condition: &str, seed: u64) -> PyResult<Graph> {
    let condition = condition_of(condition)?;
    let real = Arc::clone(&graph.inner);
    let inner = py.detach(|| match condition.graph(&real, seed) {
        Some(control) => Arc::new(control),
        None => real,
    });
    Ok(Graph { inner })
}

/// The content hash of a harness given as JSON: the same for two texts that say
/// the same thing. Raises `ValueError` if the text is not a valid harness.
#[pyfunction]
pub fn harness_id(harness: &str) -> PyResult<String> {
    Ok(Harness::from_json(harness).map_err(to_python)?.id())
}

/// A harness resolved against a graph file, for running one fly.
///
/// A tick is `apply` (sensor values become input on neurons), an advance of the
/// population, and `read` (spikes become actuator values). `tick` does all three
/// for one fly.
#[pyclass(module = "drosophila.rs")]
pub struct Rig {
    inner: harness::Rig,
}

#[pymethods]
impl Rig {
    /// Resolves a harness, given as JSON, against a graph file. Raises
    /// `ValueError` if a channel does not exist or a target does not match the
    /// neurons it says.
    #[new]
    #[pyo3(signature = (harness, file, *, condition="intact"))]
    fn new(harness: &str, file: &crate::rs::GraphFile, condition: &str) -> PyResult<Self> {
        let harness = Harness::from_json(harness).map_err(to_python)?;
        let mut inner = harness::Rig::new(&harness, file.core()).map_err(to_python)?;
        inner.set_condition(condition_of(condition)?);
        Ok(Self { inner })
    }

    /// What this run is a control for.
    #[getter]
    fn condition(&self) -> &'static str {
        self.inner.condition().name()
    }

    /// The neurons the harness drives, by any sense, ascending.
    fn driven_neurons(&self) -> Vec<u32> {
        self.inner.driven_neurons()
    }

    /// A second rig in the same state, for another fly or as a checkpoint.
    fn copy(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }

    /// Prepares a fly for this rig: its spike counters count the groups the
    /// harness reads.
    fn attach(&mut self, flies: &mut Population, fly: usize) -> PyResult<()> {
        each!(&mut flies.width, population => {
            self.inner.attach(fly_mut_of(population, fly)?).map_err(to_python)
        })
    }

    /// Turns sensor values into input on a fly's neurons. One value per element of
    /// every sensor channel, in the order of `channel_values`.
    fn apply(&mut self, flies: &mut Population, fly: usize, sensors: Vec<f64>) -> PyResult<()> {
        each!(&mut flies.width, population => {
            self.inner.apply(fly_mut_of(population, fly)?, &sensors).map_err(to_python)
        })
    }

    /// Reads the actuator values from the spikes a fly has fired since the last
    /// read, which took `ms` milliseconds. One value per element of every actuator
    /// channel; channels the harness does not read are zero.
    fn read(&mut self, flies: &Population, fly: usize, ms: f64) -> PyResult<Vec<f64>> {
        if ms.is_nan() || ms <= 0.0 {
            return Err(PyValueError::new_err("a read covers a time above zero"));
        }
        each!(&flies.width, population => {
            Ok(self.inner.read(fly_of(population, fly)?, ms))
        })
    }

    /// One tick for one fly: apply, advance by `steps`, read.
    fn tick(
        &mut self,
        py: Python<'_>,
        flies: &mut Population,
        fly: usize,
        sensors: Vec<f64>,
        steps: u64,
    ) -> PyResult<Vec<f64>> {
        if steps == 0 {
            return Err(PyValueError::new_err(
                "a tick advances by at least one step",
            ));
        }
        each!(&mut flies.width, population => {
            let fly = fly_mut_of(population, fly)?;
            let inner = &mut self.inner;
            py.detach(|| inner.tick(fly, &sensors, steps)).map_err(to_python)
        })
    }

    /// Takes the decoders' present smoothed rates as rest. Call after warming up.
    fn calibrate(&mut self) {
        self.inner.calibrate();
    }

    /// Suppresses an event actuator for `ms`.
    #[pyo3(signature = (channel, ms, *, element=""))]
    fn veto(&mut self, channel: &str, ms: f64, element: &str) -> PyResult<()> {
        self.inner.veto(channel, element, ms).map_err(to_python)
    }

    /// Forgets the decoders' state and removes the input this rig applied to a fly.
    fn reset(&mut self, flies: &mut Population, fly: usize) -> PyResult<()> {
        each!(&mut flies.width, population => {
            self.inner.reset(fly_mut_of(population, fly)?).map_err(to_python)
        })
    }
}
