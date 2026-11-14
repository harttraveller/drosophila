//! Bindings for the kernel: a graph, and a population of flies running on it.
//!
//! Large arrays cross the boundary as `bytes` in little-endian order, which NumPy
//! reads with `frombuffer` without a copy on its side. Every method that runs the
//! simulation releases the interpreter lock.

use std::collections::BTreeMap;
use std::sync::Arc;

use drosophila_core::kernel::{
    self, Fly, Groups, Kernel, KernelError, Model, Network, Population as Flies, Real, rng,
};
use pyo3::exceptions::{PyException, PyIndexError, PyOverflowError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

pyo3::create_exception!(
    drosophila.rs,
    SpikeLogFull,
    PyException,
    "A fly's spike log reached its limit. Take the log and advance again."
);

fn to_python(error: KernelError) -> PyErr {
    let message = error.to_string();
    match error {
        KernelError::NeuronOutOfRange { .. } => PyIndexError::new_err(message),
        KernelError::EventLogFull { .. } => SpikeLogFull::new_err(message),
        KernelError::StepLimit => PyOverflowError::new_err(message),
        _ => PyValueError::new_err(message),
    }
}

fn little_endian<const WIDTH: usize, T: Copy>(
    values: impl IntoIterator<Item = T>,
    encode: impl Fn(T) -> [u8; WIDTH],
) -> Vec<u8> {
    values.into_iter().flat_map(encode).collect()
}

const MODEL_FIELDS: [&str; 10] = [
    "dt",
    "v_rest",
    "v_reset",
    "v_threshold",
    "tau_membrane",
    "tau_synapse",
    "refractory",
    "delay",
    "weight",
    "input_weight",
];

fn model_to_map(model: &Model) -> BTreeMap<String, f64> {
    let values = [
        model.dt,
        model.v_rest,
        model.v_reset,
        model.v_threshold,
        model.tau_membrane,
        model.tau_synapse,
        model.refractory,
        model.delay,
        model.weight,
        model.input_weight,
    ];
    MODEL_FIELDS
        .iter()
        .map(|&name| name.to_owned())
        .zip(values)
        .collect()
}

/// The published model with any of its constants replaced.
pub(crate) fn model_from_map(changes: Option<BTreeMap<String, f64>>) -> PyResult<Model> {
    let mut model = Model::shiu();
    for (name, value) in changes.unwrap_or_default() {
        let field = match name.as_str() {
            "dt" => &mut model.dt,
            "v_rest" => &mut model.v_rest,
            "v_reset" => &mut model.v_reset,
            "v_threshold" => &mut model.v_threshold,
            "tau_membrane" => &mut model.tau_membrane,
            "tau_synapse" => &mut model.tau_synapse,
            "refractory" => &mut model.refractory,
            "delay" => &mut model.delay,
            "weight" => &mut model.weight,
            "input_weight" => &mut model.input_weight,
            _ => {
                return Err(PyValueError::new_err(format!(
                    "unknown model constant '{name}'; known: {}",
                    MODEL_FIELDS.join(", ")
                )));
            }
        };
        *field = value;
    }
    Ok(model)
}

/// The constants of the published model (Shiu et al. 2024): times in milliseconds,
/// voltages in millivolts.
#[pyfunction]
pub fn shiu_model() -> BTreeMap<String, f64> {
    model_to_map(&Model::shiu())
}

/// The steps, from `first_step` on, at which a neuron with an input rate receives
/// a random input event, for a fly with this seed. The kernel's random numbers are
/// a function of (seed, neuron, step) alone, so this is exactly what a fly does.
#[pyfunction]
#[pyo3(signature = (seed, neuron, hz, first_step, steps, *, dt=0.1))]
pub fn input_events(
    seed: u64,
    neuron: u32,
    hz: f64,
    first_step: u64,
    steps: u64,
    dt: f64,
) -> PyResult<Vec<u64>> {
    let probability = hz * dt / 1000.0;
    if !(0.0..=1.0 + 1e-9).contains(&probability) {
        return Err(PyValueError::new_err(format!(
            "a rate of {hz} Hz is not between 0 and one event per step"
        )));
    }
    let chance = rng::chance(probability);
    let key = rng::key(seed, rng::Stream::Input, neuron);
    Ok((first_step..first_step + steps)
        .filter(|&step| rng::happens(rng::draw_keyed(key, step), chance))
        .collect())
}

/// A directed graph of neurons with a signed contact count on every edge. Read-only
/// and shared: a population made from it does not copy it.
#[pyclass(frozen, module = "drosophila.rs")]
pub struct Graph {
    pub(crate) inner: Arc<kernel::Graph>,
}

#[pymethods]
impl Graph {
    /// Builds a graph from a list of edges, in any order. An edge is a source, a
    /// target and a signed contact count that is not zero. A pair of neurons may
    /// have at most one edge in each direction.
    #[staticmethod]
    fn from_edges(
        neuron_count: usize,
        sources: Vec<u32>,
        targets: Vec<u32>,
        counts: Vec<i16>,
    ) -> PyResult<Self> {
        if sources.len() != targets.len() || sources.len() != counts.len() {
            return Err(PyValueError::new_err(
                "sources, targets and counts differ in length",
            ));
        }
        if let Some(&neuron) = sources.iter().find(|&&s| s as usize >= neuron_count) {
            return Err(PyIndexError::new_err(format!(
                "source {neuron} is out of range for {neuron_count} neurons"
            )));
        }
        let mut order: Vec<usize> = (0..sources.len()).collect();
        order.sort_unstable_by_key(|&edge| (sources[edge], targets[edge]));
        let mut row_ptr = vec![0u32; neuron_count + 1];
        for &source in &sources {
            row_ptr[source as usize + 1] += 1;
        }
        for neuron in 0..neuron_count {
            row_ptr[neuron + 1] += row_ptr[neuron];
        }
        let graph = kernel::Graph::from_parts(
            row_ptr,
            order.iter().map(|&edge| targets[edge]).collect(),
            order.iter().map(|&edge| counts[edge]).collect(),
        )
        .map_err(|error| PyValueError::new_err(error.to_string()))?;
        Ok(Self {
            inner: Arc::new(graph),
        })
    }

    #[getter]
    fn neuron_count(&self) -> usize {
        self.inner.neuron_count()
    }

    #[getter]
    fn edge_count(&self) -> usize {
        self.inner.edge_count()
    }

    /// The number of synaptic contacts over all edges.
    #[getter]
    fn contact_count(&self) -> u64 {
        self.inner.contact_count()
    }

    /// The targets and signed contact counts of the edges leaving a neuron.
    fn out_edges(&self, neuron: u32) -> PyResult<(Vec<u32>, Vec<i16>)> {
        if neuron as usize >= self.inner.neuron_count() {
            return Err(PyIndexError::new_err(format!(
                "neuron {neuron} is out of range for {} neurons",
                self.inner.neuron_count()
            )));
        }
        let (targets, counts) = self.inner.out_edges(neuron);
        Ok((targets.to_vec(), counts.to_vec()))
    }

    /// The graph's three arrays as little-endian bytes: row offsets (`u32`, one per
    /// neuron plus one), targets (`u32`) and signed contact counts (`i16`). Neuron
    /// `i` owns the edges from `offsets[i]` to `offsets[i + 1]`.
    fn arrays<'py>(
        &self,
        py: Python<'py>,
    ) -> (
        Bound<'py, PyBytes>,
        Bound<'py, PyBytes>,
        Bound<'py, PyBytes>,
    ) {
        let graph = &self.inner;
        let row_ptr = little_endian(graph.row_ptr().iter().copied(), u32::to_le_bytes);
        let targets = little_endian(graph.targets().iter().copied(), u32::to_le_bytes);
        let counts = little_endian(graph.counts().iter().copied(), i16::to_le_bytes);
        (
            PyBytes::new(py, &row_ptr),
            PyBytes::new(py, &targets),
            PyBytes::new(py, &counts),
        )
    }
}

/// The flies, at one of the two floating-point widths.
pub(crate) enum Width {
    F32(Flies<f32>),
    F64(Flies<f64>),
}

/// Runs an expression on the population whatever its width.
#[macro_export]
macro_rules! each {
    ($width:expr, $flies:ident => $body:expr) => {
        match $width {
            Width::F32($flies) => $body,
            Width::F64($flies) => $body,
        }
    };
}

pub(crate) fn fly_of<R: Real>(flies: &Flies<R>, index: usize) -> PyResult<&Fly<R>> {
    flies.fly(index).ok_or_else(|| missing(index, flies.len()))
}

pub(crate) fn fly_mut_of<R: Real>(flies: &mut Flies<R>, index: usize) -> PyResult<&mut Fly<R>> {
    let count = flies.len();
    flies.fly_mut(index).ok_or_else(|| missing(index, count))
}

fn missing(index: usize, count: usize) -> PyErr {
    PyIndexError::new_err(format!("fly {index} is out of range for {count} flies"))
}

/// Several flies running the spiking model on one shared graph.
///
/// Every method that concerns one fly takes its index first. A fly's results depend
/// on its own seed and input only: not on the other flies, not on the number of
/// threads, and not on how a run is split into calls.
#[pyclass(module = "drosophila.rs")]
pub struct Population {
    pub(crate) width: Width,
    model: Model,
}

#[pymethods]
impl Population {
    /// One fly per seed, each at rest at step 0.
    ///
    /// `kernel` is `lazy` (skips neurons that cannot fire; the one to use) or
    /// `dense` (updates every neuron every step; the reference). `precision` is
    /// `f32` or `f64`. `model` replaces constants of the published model, by name.
    #[new]
    #[pyo3(signature = (graph, seeds, *, kernel="lazy", precision="f32", model=None))]
    fn new(
        graph: &Graph,
        seeds: Vec<u64>,
        kernel: &str,
        precision: &str,
        model: Option<BTreeMap<String, f64>>,
    ) -> PyResult<Self> {
        let kernel = match kernel {
            "lazy" => Kernel::Lazy,
            "dense" => Kernel::Dense,
            other => {
                return Err(PyValueError::new_err(format!(
                    "unknown kernel '{other}'; use 'lazy' or 'dense'"
                )));
            }
        };
        let model = model_from_map(model)?;
        let graph = Arc::clone(&graph.inner);
        let width = match precision {
            "f32" => Width::F32(Flies::new(
                Network::new(graph, model).map_err(to_python)?,
                kernel,
                &seeds,
            )),
            "f64" => Width::F64(Flies::new(
                Network::new(graph, model).map_err(to_python)?,
                kernel,
                &seeds,
            )),
            other => {
                return Err(PyValueError::new_err(format!(
                    "unknown precision '{other}'; use 'f32' or 'f64'"
                )));
            }
        };
        Ok(Self { width, model })
    }

    #[getter]
    fn fly_count(&self) -> usize {
        each!(&self.width, flies => flies.len())
    }

    #[getter]
    fn neuron_count(&self) -> usize {
        each!(&self.width, flies => flies.network().neuron_count())
    }

    /// `lazy` or `dense`.
    #[getter]
    fn kernel(&self) -> &'static str {
        each!(&self.width, flies => flies.kernel().name())
    }

    /// `f32` or `f64`.
    #[getter]
    fn precision(&self) -> &'static str {
        match self.width {
            Width::F32(_) => "f32",
            Width::F64(_) => "f64",
        }
    }

    /// The model's constants by name: times in milliseconds, voltages in millivolts.
    #[getter]
    fn model(&self) -> BTreeMap<String, f64> {
        model_to_map(&self.model)
    }

    /// The delay from a spike to its arrival, in steps.
    #[getter]
    fn delay_steps(&self) -> u32 {
        self.model.delay_steps()
    }

    /// The number of steps from a spike to the neuron's next update.
    #[getter]
    fn refractory_steps(&self) -> u32 {
        self.model.refractory_steps()
    }

    /// Adds a fly at rest and returns its index.
    fn add(&mut self, seed: u64) -> usize {
        each!(&mut self.width, flies => flies.add(seed))
    }

    /// The number of steps a fly has completed.
    fn step(&self, fly: usize) -> PyResult<u64> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.step()))
    }

    fn seed(&self, fly: usize) -> PyResult<u64> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.seed()))
    }

    /// Changes a fly's seed. Its state is untouched; random input from the next
    /// step on follows the new seed.
    fn set_seed(&mut self, fly: usize, seed: u64) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.set_seed(seed);
            Ok(())
        })
    }

    /// Gives neurons random input events at `hz` events per second each. With
    /// `exempt`, they also lose their refractory period, as in the published
    /// model. A rate of 0 stops the input.
    #[pyo3(signature = (fly, neurons, hz, *, exempt=true))]
    fn drive(&mut self, fly: usize, neurons: Vec<u32>, hz: f64, exempt: bool) -> PyResult<()> {
        each!(&mut self.width, flies => {
            let fly = fly_mut_of(flies, fly)?;
            for neuron in neurons {
                fly.set_rate(neuron, hz).map_err(to_python)?;
                if exempt {
                    fly.set_exempt(neuron, true).map_err(to_python)?;
                }
            }
            Ok(())
        })
    }

    /// The rate of random input events to a neuron.
    fn rate(&self, fly: usize, neuron: u32) -> PyResult<f64> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.rate(neuron)))
    }

    /// Stops all of a fly's random input.
    fn clear_rates(&mut self, fly: usize) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.clear_rates();
            Ok(())
        })
    }

    /// Gives neurons no refractory period, or gives it back.
    #[pyo3(signature = (fly, neurons, exempt=true))]
    fn set_exempt(&mut self, fly: usize, neurons: Vec<u32>, exempt: bool) -> PyResult<()> {
        each!(&mut self.width, flies => {
            let fly = fly_mut_of(flies, fly)?;
            for neuron in neurons {
                fly.set_exempt(neuron, exempt).map_err(to_python)?;
            }
            Ok(())
        })
    }

    /// Holds a current on neurons, given as the depolarisation in millivolts each
    /// would settle at with no other input. More than the distance from rest to
    /// threshold (7 mV in the published model) makes a neuron fire by itself:
    /// 15 mV is 68 spikes per second, 30 mV is 133. Zero removes the current.
    fn set_current(&mut self, fly: usize, neurons: Vec<u32>, millivolts: f64) -> PyResult<()> {
        each!(&mut self.width, flies => {
            let fly = fly_mut_of(flies, fly)?;
            for neuron in neurons {
                fly.set_current(neuron, millivolts).map_err(to_python)?;
            }
            Ok(())
        })
    }

    /// The current held on a neuron, in millivolts.
    fn current(&self, fly: usize, neuron: u32) -> PyResult<f64> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.current(neuron)))
    }

    /// Removes every current a fly holds.
    fn clear_currents(&mut self, fly: usize) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.clear_currents();
            Ok(())
        })
    }

    /// Schedules input events: event `i` reaches `neurons[i]` at step `steps[i]`.
    /// They must be in ascending order of (step, neuron), without repeats, and not
    /// before the fly's current step.
    fn add_events(&mut self, fly: usize, steps: Vec<u64>, neurons: Vec<u32>) -> PyResult<()> {
        if steps.len() != neurons.len() {
            return Err(PyValueError::new_err("steps and neurons differ in length"));
        }
        let events: Vec<(u64, u32)> = steps.into_iter().zip(neurons).collect();
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.add_events(&events).map_err(to_python)
        })
    }

    /// Silences neurons, or lets them speak again. A silenced neuron fires as
    /// before and its spikes are counted, but they are delivered to no one.
    #[pyo3(signature = (fly, neurons, silenced=true))]
    fn set_silenced(&mut self, fly: usize, neurons: Vec<u32>, silenced: bool) -> PyResult<()> {
        each!(&mut self.width, flies => {
            let fly = fly_mut_of(flies, fly)?;
            for neuron in neurons {
                fly.set_silenced(neuron, silenced).map_err(to_python)?;
            }
            Ok(())
        })
    }

    /// Sets the gain of neurons: a factor on the synaptic input each receives.
    /// 1 is neutral.
    fn set_gain(&mut self, fly: usize, neurons: Vec<u32>, gain: f64) -> PyResult<()> {
        each!(&mut self.width, flies => {
            let fly = fly_mut_of(flies, fly)?;
            for neuron in neurons {
                fly.set_gain(neuron, gain).map_err(to_python)?;
            }
            Ok(())
        })
    }

    /// A neuron's gain.
    fn gain(&self, fly: usize, neuron: u32) -> PyResult<f64> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.gain(neuron)))
    }

    /// Sets the signed contact count from one neuron to another, for one fly only.
    /// The shared graph is not changed.
    fn set_weight(&mut self, fly: usize, source: u32, target: u32, contacts: i32) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?
                .set_weight(source, target, contacts)
                .map_err(to_python)
        })
    }

    /// The signed contact count from one neuron to another as a fly sees it.
    fn weight(&self, fly: usize, source: u32, target: u32) -> PyResult<i32> {
        each!(&self.width, flies => {
            fly_of(flies, fly)?.weight(source, target).map_err(to_python)
        })
    }

    /// Advances every fly by `steps`, on up to `threads` threads (0 means one per
    /// available core). If a fly cannot go on, the others still finish and the
    /// first error is raised.
    #[pyo3(signature = (steps, *, threads=0))]
    fn advance(&mut self, py: Python<'_>, steps: u64, threads: usize) -> PyResult<()> {
        let results = py.detach(|| each!(&mut self.width, flies => flies.advance(steps, threads)));
        match results
            .into_iter()
            .enumerate()
            .find(|(_, result)| result.is_err())
        {
            Some((fly, Err(error))) => {
                let error = to_python(error);
                let _ = error.add_note(py, format!("raised by fly {fly}"));
                Err(error)
            }
            _ => Ok(()),
        }
    }

    /// Advances one fly by `steps` and leaves the others where they are.
    fn advance_fly(&mut self, py: Python<'_>, fly: usize, steps: u64) -> PyResult<()> {
        each!(&mut self.width, flies => {
            let fly = fly_mut_of(flies, fly)?;
            py.detach(|| fly.advance(steps)).map_err(to_python)
        })
    }

    /// Returns a fly to rest at step 0 and forgets its scheduled input events.
    /// Rates, the seed, silencing, gains, weight changes and counters are kept.
    fn reset(&mut self, fly: usize) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.reset();
            Ok(())
        })
    }

    /// Puts every neuron of a fly at rest and discards its spikes in transit,
    /// without turning the clock back. The step count, scheduled input events,
    /// rates, the seed and every per-fly change are kept.
    fn rest(&mut self, fly: usize) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.rest();
            Ok(())
        })
    }

    /// Everything that decides what a fly does next, as bytes. Counters and the
    /// spike log are not part of it.
    fn checkpoint<'py>(&self, py: Python<'py>, fly: usize) -> PyResult<Bound<'py, PyBytes>> {
        each!(&self.width, flies => {
            Ok(PyBytes::new(py, &fly_of(flies, fly)?.checkpoint()))
        })
    }

    /// Puts a fly in the state a checkpoint describes. The checkpoint must come
    /// from a fly on the same graph, model, kernel and precision.
    fn restore(&mut self, fly: usize, checkpoint: &[u8]) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.restore(checkpoint).map_err(to_python)
        })
    }

    /// Copies one fly's whole state into others. Each keeps its own seed, so the
    /// copies part ways as soon as random input arrives.
    fn copy_state(&mut self, source: usize, targets: Vec<usize>) -> PyResult<()> {
        each!(&mut self.width, flies => {
            for &index in targets.iter().chain([&source]) {
                fly_of(flies, index)?;
            }
            flies.copy_state(source, &targets);
            Ok(())
        })
    }

    /// A 64-bit fingerprint of a fly's checkpoint: equal for two flies exactly when
    /// everything that decides their future is equal, bit for bit.
    fn state_hash(&self, fly: usize) -> PyResult<u64> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.state_hash()))
    }

    /// Every neuron's voltage above rest and synaptic variable, in millivolts, as
    /// two arrays of little-endian `f64`. The conversion from `f32` is exact.
    fn states<'py>(
        &self,
        py: Python<'py>,
        fly: usize,
    ) -> PyResult<(Bound<'py, PyBytes>, Bound<'py, PyBytes>)> {
        each!(&self.width, flies => {
            let (u, g) = fly_of(flies, fly)?.states();
            let bytes = |values: Vec<_>| {
                little_endian(values.into_iter().map(Real::to_f64), f64::to_le_bytes)
            };
            Ok((PyBytes::new(py, &bytes(u)), PyBytes::new(py, &bytes(g))))
        })
    }

    /// Counts spikes per group for every fly, from zero. `groups[k]` lists the
    /// neurons of group `k`; a neuron may be in several. An empty list stops.
    fn set_groups(&mut self, groups: Vec<Vec<u32>>) -> PyResult<()> {
        each!(&mut self.width, flies => {
            let shared = if groups.is_empty() {
                None
            } else {
                let neurons = flies.network().neuron_count();
                Some(Arc::new(Groups::new(neurons, &groups).map_err(to_python)?))
            };
            for fly in flies.flies_mut() {
                fly.readout_mut().set_groups(shared.clone());
            }
            Ok(())
        })
    }

    /// A fly's spikes per group since its counters were last cleared.
    fn group_counts(&self, fly: usize) -> PyResult<Vec<u64>> {
        each!(&self.width, flies => {
            Ok(fly_of(flies, fly)?.readout().group_counts().to_vec())
        })
    }

    /// Starts or stops counting spikes per neuron, for every fly. Starting clears
    /// the per-neuron counts.
    fn count_neurons(&mut self, enabled: bool) {
        each!(&mut self.width, flies => {
            let neurons = flies.network().neuron_count();
            for fly in flies.flies_mut() {
                fly.readout_mut().count_neurons(enabled.then_some(neurons));
            }
        });
    }

    /// A fly's spikes per neuron since its counters were last cleared, as
    /// little-endian `u32`. Raises if per-neuron counting is off.
    fn neuron_counts<'py>(&self, py: Python<'py>, fly: usize) -> PyResult<Bound<'py, PyBytes>> {
        each!(&self.width, flies => {
            let counts = fly_of(flies, fly)?.readout().neuron_counts().ok_or_else(|| {
                PyValueError::new_err("per-neuron counting is off; call count_neurons(True)")
            })?;
            Ok(PyBytes::new(
                py,
                &little_endian(counts.iter().copied(), u32::to_le_bytes),
            ))
        })
    }

    /// A fly's spikes since its counters were last cleared.
    fn spike_count(&self, fly: usize) -> PyResult<u64> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.readout().total()))
    }

    /// Sets a fly's counters to zero. Its spike log is left alone.
    fn clear_counts(&mut self, fly: usize) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.readout_mut().clear_counts();
            Ok(())
        })
    }

    /// Starts logging every spike of a fly, or stops with `None`. When the log
    /// holds `limit` spikes the fly stops at a step boundary and `advance` raises
    /// `SpikeLogFull`; take the log and advance again. Nothing is ever dropped.
    #[pyo3(signature = (fly, limit))]
    fn log_spikes(&mut self, fly: usize, limit: Option<usize>) -> PyResult<()> {
        each!(&mut self.width, flies => {
            fly_mut_of(flies, fly)?.readout_mut().log_events(limit);
            Ok(())
        })
    }

    /// Hands over a fly's logged spikes and empties the log: the step and the
    /// neuron of each, as two arrays of little-endian `u32`, ascending by step and
    /// by neuron within a step.
    fn take_spikes<'py>(
        &mut self,
        py: Python<'py>,
        fly: usize,
    ) -> PyResult<(Bound<'py, PyBytes>, Bound<'py, PyBytes>)> {
        each!(&mut self.width, flies => {
            let events = fly_mut_of(flies, fly)?.readout_mut().take_events();
            Ok((
                PyBytes::new(py, &little_endian(events.steps, u32::to_le_bytes)),
                PyBytes::new(py, &little_endian(events.neurons, u32::to_le_bytes)),
            ))
        })
    }

    /// The work a fly has done since it was made or last reset, by name: `updates`
    /// (neuron updates), `delivered` (edges a spike was delivered over), `inhibited`
    /// (times a neuron received net inhibition), `dropped` (inputs that reached a
    /// frozen neuron) and `woken` (sleeping neurons woken by the lazy kernel).
    fn work(&self, fly: usize) -> PyResult<BTreeMap<&'static str, u64>> {
        each!(&self.width, flies => {
            let stats = fly_of(flies, fly)?.stats();
            Ok(BTreeMap::from([
                ("updates", stats.updates),
                ("delivered", stats.delivered),
                ("inhibited", stats.inhibited),
                ("dropped", stats.dropped),
                ("woken", stats.woken),
            ]))
        })
    }

    /// How many neurons the lazy kernel is stepping right now; every neuron, for
    /// the dense kernel.
    fn awake_count(&self, fly: usize) -> PyResult<usize> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.awake_count()))
    }

    /// The memory a fly holds, in bytes, not counting the shared graph.
    fn memory(&self, fly: usize) -> PyResult<usize> {
        each!(&self.width, flies => Ok(fly_of(flies, fly)?.memory()))
    }
}
