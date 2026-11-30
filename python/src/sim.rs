//! Bindings for the simulated fly: a brain, a harness and a clock in one object,
//! with warm-up, checkpoints, recording and replay.

use std::collections::BTreeMap;

use drosophila_core::harness::{Harness, InputKind};
use drosophila_core::kernel::{Kernel, Real};
use drosophila_core::sim::{self, Options, Recording, Replay, SimError};
use pyo3::exceptions::{PyIndexError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use crate::brain::model_from_map;
use crate::harness::condition_of;

pyo3::create_exception!(
    drosophila.rs,
    ReplayDiverged,
    PyValueError,
    "A replay did not pass through the states its recording did."
);

fn to_python(error: SimError) -> PyErr {
    let message = error.to_string();
    match error {
        SimError::Kernel(drosophila_core::kernel::KernelError::NeuronOutOfRange { .. }) => {
            PyIndexError::new_err(message)
        }
        SimError::NotFresh => PyRuntimeError::new_err(message),
        SimError::Diverged { .. } => ReplayDiverged::new_err(message),
        _ => PyValueError::new_err(message),
    }
}

enum Inner {
    F32(sim::Fly<f32>),
    F64(sim::Fly<f64>),
}

/// Runs the same expression on a fly of either number type.
macro_rules! on {
    ($inner:expr, $fly:ident => $body:expr) => {
        match $inner {
            Inner::F32($fly) => $body,
            Inner::F64($fly) => $body,
        }
    };
}

fn silence<R: Real>(fly: &mut sim::Fly<R>, neurons: &[u32], silenced: bool) -> PyResult<()> {
    for &neuron in neurons {
        fly.brain_mut()
            .set_silenced(neuron, silenced)
            .map_err(|error| to_python(SimError::Kernel(error)))?;
    }
    Ok(())
}

/// A fly's whole state at one moment. Opaque: give it back to `Fly.restore`.
#[pyclass(module = "drosophila.rs", frozen)]
pub struct FlyCheckpoint {
    inner: sim::Checkpoint,
}

/// A brain on a graph, connected to a body's channels by a harness, with a clock.
///
/// Each tick takes one value per element of every sensor channel and returns one
/// value per element of every actuator channel, in the order of `channel_values`.
#[pyclass(module = "drosophila.rs")]
pub struct Fly {
    inner: Inner,
    /// A replay being run one tick at a time.
    replay: Option<Replay>,
}

#[pymethods]
impl Fly {
    /// A fly at rest on a graph file, under a harness given as JSON. Under a
    /// condition that changes the wiring, the fly runs on a control graph made
    /// with `control_seed`.
    #[new]
    #[pyo3(signature = (harness, file, *, model=None, kernel="lazy", precision="f32", seed=0,
                        condition="intact", control_seed=0, tick_ms=20.0))]
    #[expect(clippy::too_many_arguments)]
    fn new(
        harness: &str,
        file: &crate::rs::GraphFile,
        model: Option<BTreeMap<String, f64>>,
        kernel: &str,
        precision: &str,
        seed: u64,
        condition: &str,
        control_seed: u64,
        tick_ms: f64,
    ) -> PyResult<Self> {
        let harness =
            Harness::from_json(harness).map_err(|error| to_python(SimError::Harness(error)))?;
        let options = Options {
            model: model_from_map(model)?,
            kernel: match kernel {
                "lazy" => Kernel::Lazy,
                "dense" => Kernel::Dense,
                other => {
                    return Err(PyValueError::new_err(format!(
                        "unknown kernel '{other}'; use 'lazy' or 'dense'"
                    )));
                }
            },
            seed,
            condition: condition_of(condition)?,
            control_seed,
            tick_ms,
        };
        let inner = match precision {
            "f32" => Inner::F32(sim::Fly::new(file.core(), &harness, options).map_err(to_python)?),
            "f64" => Inner::F64(sim::Fly::new(file.core(), &harness, options).map_err(to_python)?),
            other => {
                return Err(PyValueError::new_err(format!(
                    "unknown precision '{other}'; use 'f32' or 'f64'"
                )));
            }
        };
        Ok(Self {
            inner,
            replay: None,
        })
    }

    /// One tick: the sensor values become input on neurons, the brain advances by
    /// the tick, and the actuator values are read from its spikes.
    fn tick(&mut self, py: Python<'_>, sensors: Vec<f64>) -> PyResult<Vec<f64>> {
        on!(&mut self.inner, fly => py.detach(|| fly.tick(&sensors)).map_err(to_python))
    }

    /// Runs for `seconds` with these sensor values (all zero if omitted),
    /// discarding what the fly does, then takes the present activity as rest
    /// unless `calibrate` is false.
    #[pyo3(signature = (seconds, sensors=None, *, calibrate=true))]
    fn warm_up(
        &mut self,
        py: Python<'_>,
        seconds: f64,
        sensors: Option<Vec<f64>>,
        calibrate: bool,
    ) -> PyResult<()> {
        on!(&mut self.inner, fly => {
            let sensors = sensors.unwrap_or_else(|| vec![0.0; fly.layout().sensor_count()]);
            py.detach(|| fly.warm_up(seconds, &sensors, calibrate)).map_err(to_python)
        })
    }

    /// Takes the decoders' present smoothed rates as rest.
    fn calibrate(&mut self) {
        on!(&mut self.inner, fly => fly.calibrate());
    }

    /// Suppresses an event actuator for `ms`.
    #[pyo3(signature = (channel, ms, *, element=""))]
    fn veto(&mut self, channel: &str, ms: f64, element: &str) -> PyResult<()> {
        on!(&mut self.inner, fly => fly.veto(channel, element, ms).map_err(to_python))
    }

    /// Back to time zero and rest, with a new seed if one is given. Calibration
    /// and a recording in progress are forgotten.
    #[pyo3(signature = (seed=None))]
    fn reset(&mut self, seed: Option<u64>) -> PyResult<()> {
        self.replay = None;
        on!(&mut self.inner, fly => fly.reset(seed).map_err(to_python))
    }

    /// The fly's whole state: the brain's, the decoders' and the clock's.
    fn checkpoint(&self) -> FlyCheckpoint {
        FlyCheckpoint {
            inner: on!(&self.inner, fly => fly.checkpoint()),
        }
    }

    /// Returns to a checkpoint taken from this fly or from another of the same
    /// graph, harness, model and precision. A recording in progress ends.
    fn restore(&mut self, checkpoint: &FlyCheckpoint) -> PyResult<()> {
        self.replay = None;
        on!(&mut self.inner, fly => fly.restore(&checkpoint.inner).map_err(to_python))
    }

    /// Starts recording everything that enters the fly, with a state hash every
    /// `hash_every` ticks. Raises `RuntimeError` unless the fly is new or has
    /// just been reset.
    #[pyo3(signature = (*, hash_every=50))]
    fn record(&mut self, hash_every: u64) -> PyResult<()> {
        on!(&mut self.inner, fly => fly.record(hash_every).map_err(to_python))
    }

    /// Whether a recording is in progress.
    #[getter]
    fn recording(&self) -> bool {
        on!(&self.inner, fly => fly.recording().is_some())
    }

    /// Ends the recording and returns it as JSON, or `None` if there was none.
    fn finish_recording(&mut self) -> Option<String> {
        on!(&mut self.inner, fly => fly.finish_recording()).map(|recording| recording.to_json())
    }

    /// Resets the fly and runs a recording again, returning the actuator values
    /// of every tick. Raises `ValueError` if the recording was made on another
    /// graph, harness, model or condition, and `ReplayDiverged` if the brain does
    /// not pass through the states the recording did.
    fn replay(&mut self, py: Python<'_>, recording: &str) -> PyResult<Vec<Vec<f64>>> {
        let recording = Recording::from_json(recording).map_err(to_python)?;
        on!(&mut self.inner, fly => py.detach(|| fly.replay(&recording)).map_err(to_python))
    }

    /// Resets the fly and prepares to run a recording again one tick at a time
    /// with `step_replay`, for a caller that reads something between ticks.
    /// Raises as `replay` does.
    fn start_replay(&mut self, recording: &str) -> PyResult<()> {
        let recording = Recording::from_json(recording).map_err(to_python)?;
        self.replay = None;
        let replay =
            on!(&mut self.inner, fly => fly.start_replay(&recording)).map_err(to_python)?;
        self.replay = Some(replay);
        Ok(())
    }

    /// The next tick of the replay begun with `start_replay`: its actuator
    /// values, or `None` when the recording has been run to its end. Raises
    /// `RuntimeError` if no replay was started.
    fn step_replay(&mut self, py: Python<'_>) -> PyResult<Option<Vec<f64>>> {
        let Some(replay) = &mut self.replay else {
            return Err(PyRuntimeError::new_err(
                "no replay is in progress; call start_replay first",
            ));
        };
        let stepped = on!(&mut self.inner, fly => py.detach(|| fly.step_replay(replay)));
        match stepped {
            Ok(Some(actuators)) => Ok(Some(actuators)),
            Ok(None) => {
                self.replay = None;
                Ok(None)
            }
            Err(error) => {
                self.replay = None;
                Err(to_python(error))
            }
        }
    }

    /// Holds a current on neurons, beside what the harness gives them, in the
    /// millivolts each would settle at. It replaces any current set this way
    /// before, stays until changed or until a reset, and takes effect at the
    /// next tick. This is how a sense written as a function reaches the brain.
    fn drive_current(&mut self, neurons: Vec<u32>, millivolts: f64) -> PyResult<()> {
        on!(&mut self.inner, fly => fly.drive(InputKind::Current, &neurons, millivolts))
            .map_err(to_python)
    }

    /// Gives neurons random input events at `hz`, beside what the harness gives
    /// them. As `drive_current`, for a rate.
    fn drive_rate(&mut self, neurons: Vec<u32>, hz: f64) -> PyResult<()> {
        on!(&mut self.inner, fly => fly.drive(InputKind::Rate, &neurons, hz)).map_err(to_python)
    }

    /// Sets the gain of neurons: a factor on the synaptic input each receives.
    /// 1 is neutral. Kept through a reset, and not part of a recording.
    fn set_gain(&mut self, neurons: Vec<u32>, gain: f64) -> PyResult<()> {
        on!(&mut self.inner, fly => {
            for &neuron in &neurons {
                fly.brain_mut()
                    .set_gain(neuron, gain)
                    .map_err(|error| to_python(SimError::Kernel(error)))?;
            }
            Ok(())
        })
    }

    /// Starts or stops counting spikes per neuron. Starting clears the counts.
    fn count_neurons(&mut self, on: bool) {
        on!(&mut self.inner, fly => {
            let neurons = fly.brain().neuron_count();
            fly.brain_mut().readout_mut().count_neurons(on.then_some(neurons));
        });
    }

    /// Spikes per neuron since the fly was made, reset or restored from a
    /// checkpoint, as little-endian `u32`. Raises `ValueError` if per-neuron
    /// counting is off.
    fn neuron_counts<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        on!(&self.inner, fly => {
            let counts = fly.brain().readout().neuron_counts().ok_or_else(|| {
                PyValueError::new_err("per-neuron counting is off; call count_neurons(True)")
            })?;
            let bytes: Vec<u8> = counts.iter().flat_map(|count| count.to_le_bytes()).collect();
            Ok(PyBytes::new(py, &bytes))
        })
    }

    /// Counts the spikes of a group of neurons from now on, for a readout
    /// written as a function. Returns the number to ask `watched` with. Call it
    /// between ticks.
    fn watch(&mut self, neurons: Vec<u32>) -> PyResult<usize> {
        on!(&mut self.inner, fly => fly.watch(&neurons)).map_err(to_python)
    }

    /// The spikes a watched group fired in the last tick, all its neurons
    /// together. Raises `IndexError` if there is no such group.
    fn watched(&self, index: usize) -> PyResult<f64> {
        on!(&self.inner, fly => fly.watched(index))
            .ok_or_else(|| PyIndexError::new_err(format!("no watched group {index}")))
    }

    /// Silences neurons (their spikes reach no one) or lets them speak again.
    /// Kept through a reset, and not part of a recording.
    #[pyo3(signature = (neurons, silenced=true))]
    fn set_silenced(&mut self, neurons: Vec<u32>, silenced: bool) -> PyResult<()> {
        on!(&mut self.inner, fly => silence(fly, &neurons, silenced))
    }

    /// The neurons the harness drives, by any sense, ascending.
    fn driven_neurons(&self) -> Vec<u32> {
        on!(&self.inner, fly => fly.rig().driven_neurons())
    }

    /// The number of spikes the fly has fired since it was made, reset or
    /// restored from a checkpoint.
    #[getter]
    fn spike_count(&self) -> u64 {
        on!(&self.inner, fly => fly.brain().readout().total())
    }

    /// The number of ticks run since the fly was made or reset.
    #[getter]
    fn ticks(&self) -> u64 {
        on!(&self.inner, fly => fly.ticks())
    }

    /// The length of a tick in milliseconds.
    #[getter]
    fn tick_ms(&self) -> f64 {
        on!(&self.inner, fly => fly.tick_ms())
    }

    /// Fly time in milliseconds since the fly was made or reset.
    #[getter]
    fn time_ms(&self) -> f64 {
        on!(&self.inner, fly => fly.time_ms())
    }

    /// What this run is a control for.
    #[getter]
    fn condition(&self) -> &'static str {
        on!(&self.inner, fly => fly.condition().name())
    }

    /// The seed of the fly's random input.
    #[getter]
    fn seed(&self) -> u64 {
        on!(&self.inner, fly => fly.seed())
    }

    /// A hash of the brain's state.
    #[getter]
    fn state_hash(&self) -> u64 {
        on!(&self.inner, fly => fly.state_hash())
    }

    /// "f32" or "f64": the width of the brain's state.
    #[getter]
    fn precision(&self) -> &'static str {
        match self.inner {
            Inner::F32(_) => "f32",
            Inner::F64(_) => "f64",
        }
    }
}
