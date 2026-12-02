//! Small networks for the kernel's tests: made by hand, at random from a seed, or
//! read from a golden file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drosophila_core::kernel::rng::{self, Stream};
use drosophila_core::kernel::{Fly, GradedKind, Graph, Kernel, Model, Network, Real, Release};
use serde::Deserialize;

/// A graph from (source, target, signed contacts) triples in any order.
pub fn graph(neurons: usize, edges: &[(u32, u32, i16)]) -> Arc<Graph> {
    let mut sorted = edges.to_vec();
    sorted.sort_unstable();
    let mut row_ptr = vec![0u32; neurons + 1];
    for &(source, _, _) in &sorted {
        row_ptr[source as usize + 1] += 1;
    }
    for neuron in 0..neurons {
        row_ptr[neuron + 1] += row_ptr[neuron];
    }
    let targets = sorted.iter().map(|edge| edge.1).collect();
    let counts = sorted.iter().map(|edge| edge.2).collect();
    Arc::new(Graph::from_parts(row_ptr, targets, counts).unwrap())
}

/// A stream of reproducible numbers for building test networks.
pub struct Dice {
    seed: u64,
    drawn: u64,
}

impl Dice {
    pub fn new(seed: u64) -> Self {
        Self { seed, drawn: 0 }
    }

    /// A whole number below `limit`.
    pub fn below(&mut self, limit: u32) -> u32 {
        self.drawn += 1;
        let draw = rng::draw(self.seed, Stream::Input, 0xD1CE, self.drawn);
        (((draw >> 32) * u64::from(limit)) >> 32) as u32
    }

    /// Whether an event of this probability happens.
    pub fn chance(&mut self, probability: f64) -> bool {
        f64::from(self.below(1 << 24)) < probability * f64::from(1u32 << 24)
    }
}

/// Random edges: each of 100 to 600 contacts, 30% of them inhibitory. A resting
/// neuron needs about 162 contacts from one spike to fire.
pub fn random_edges(seed: u64, neurons: u32, edges: usize) -> Vec<(u32, u32, i16)> {
    let mut dice = Dice::new(seed);
    let mut pairs = BTreeMap::new();
    while pairs.len() < edges {
        let pair = (dice.below(neurons), dice.below(neurons));
        let contacts = 100 + dice.below(501) as i16;
        let sign = if dice.chance(0.3) { -1 } else { 1 };
        pairs.entry(pair).or_insert(sign * contacts);
    }
    pairs
        .into_iter()
        .map(|((source, target), count)| (source, target, count))
        .collect()
}

/// A network of the published model on a graph.
pub fn network<R: Real>(graph: &Arc<Graph>) -> Arc<Network<R>> {
    Network::new(Arc::clone(graph), Model::shiu()).unwrap()
}

/// One of Brian2's results, as `tools/golden` writes them.
#[derive(Debug, Deserialize)]
pub struct Golden {
    pub name: String,
    pub brian2: String,
    pub model: BTreeMap<String, f64>,
    pub neurons: usize,
    pub steps: u64,
    pub sources: Vec<u32>,
    pub targets: Vec<u32>,
    pub counts: Vec<i16>,
    pub event_steps: Vec<u64>,
    pub event_neurons: Vec<u32>,
    pub every_step: Vec<u32>,
    pub exempt: Vec<u32>,
    pub silenced: Vec<u32>,
    /// Neurons holding a current, and the current of each in millivolts. Absent
    /// from the files of the published model, which has no such term.
    #[serde(default)]
    pub current_neurons: Vec<u32>,
    #[serde(default)]
    pub current_mv: Vec<f64>,
    /// Neurons that do not spike, and the constants they release by. Absent from
    /// the files of the published model, which has no such neuron.
    #[serde(default)]
    pub graded: Vec<u32>,
    #[serde(default)]
    pub rectified: Vec<u32>,
    #[serde(default)]
    pub release: BTreeMap<String, f64>,
    #[serde(default)]
    pub tau_neurons: Vec<u32>,
    #[serde(default)]
    pub tau_ms: Vec<f64>,
    #[serde(default)]
    pub adapt_neurons: Vec<u32>,
    #[serde(default)]
    pub adapt_ms: Vec<f64>,
    #[serde(default)]
    pub cond_neurons: Vec<u32>,
    #[serde(default)]
    pub cond_e_exc: Vec<f64>,
    #[serde(default)]
    pub cond_e_inh: Vec<f64>,
    #[serde(default)]
    pub v_leak_neurons: Vec<u32>,
    #[serde(default)]
    pub v_leak_mv: Vec<f64>,
    pub spike_steps: Vec<u32>,
    pub spike_neurons: Vec<u32>,
    pub v: Vec<f64>,
    pub g: Vec<f64>,
    pub v_trace: Option<Vec<Vec<f64>>>,
    pub g_trace: Option<Vec<Vec<f64>>>,
}

pub fn golden_directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

impl Golden {
    pub fn load(name: &str) -> Self {
        let path = golden_directory().join(format!("{name}.json"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let golden: Self = serde_json::from_str(&text).unwrap();
        assert_eq!(golden.name, name);
        golden
    }

    pub fn graph(&self) -> Arc<Graph> {
        let edges: Vec<(u32, u32, i16)> = self
            .sources
            .iter()
            .zip(&self.targets)
            .zip(&self.counts)
            .map(|((&source, &target), &count)| (source, target, count))
            .collect();
        graph(self.neurons, &edges)
    }

    /// The model the file was generated with, which must be the published one.
    pub fn model(&self) -> Model {
        let model = Model::shiu();
        let stored = |name: &str| self.model[name];
        assert_eq!(
            [
                stored("dt"),
                stored("v_rest"),
                stored("v_reset"),
                stored("v_threshold"),
                stored("tau_membrane"),
                stored("tau_synapse"),
                stored("refractory"),
                stored("delay"),
                stored("weight"),
                stored("input_weight"),
            ],
            [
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
            ]
        );
        model
    }

    /// A fly set up with the file's network and input, logging every spike.
    pub fn fly<R: Real>(&self, kernel: Kernel) -> Fly<R> {
        let net = Network::new(self.graph(), self.model()).unwrap();
        let mut fly = Fly::new(net, kernel, 0);
        for &neuron in &self.exempt {
            fly.set_exempt(neuron, true).unwrap();
        }
        for &neuron in &self.silenced {
            fly.set_silenced(neuron, true).unwrap();
        }
        for (&neuron, &millivolts) in self.current_neurons.iter().zip(&self.current_mv) {
            fly.set_current(neuron, millivolts).unwrap();
        }
        if !self.graded.is_empty() {
            let mut release = Release::proposed();
            assert!(
                self.release.len() == 4 || self.release.len() == Release::NAMES.len(),
                "unexpected release constant count: {}",
                self.release.len()
            );
            for (name, &value) in &self.release {
                release.set(name, value).unwrap();
            }
            fly.set_release(release).unwrap();
            for &neuron in &self.graded {
                fly.set_graded(neuron, true).unwrap();
            }
            for &neuron in &self.rectified {
                fly.set_graded_kind(neuron, GradedKind::Rectified).unwrap();
            }
        }
        for (&neuron, &tau_ms) in self.tau_neurons.iter().zip(&self.tau_ms) {
            fly.set_tau_membrane(neuron, tau_ms).unwrap();
        }
        for (&neuron, &adapt_ms) in self.adapt_neurons.iter().zip(&self.adapt_ms) {
            fly.set_release_adapt(neuron, adapt_ms).unwrap();
        }
        for ((&neuron, &e_exc), &e_inh) in self
            .cond_neurons
            .iter()
            .zip(&self.cond_e_exc)
            .zip(&self.cond_e_inh)
        {
            fly.set_conductance(neuron, e_exc, e_inh).unwrap();
        }
        for (&neuron, &mv) in self.v_leak_neurons.iter().zip(&self.v_leak_mv) {
            fly.set_v_leak(neuron, mv).unwrap();
        }
        let events: Vec<(u64, u32)> = self
            .event_steps
            .iter()
            .copied()
            .zip(self.event_neurons.iter().copied())
            .collect();
        fly.add_events(&events).unwrap();
        // One event at every step: the highest rate there is, so nothing is random.
        for &neuron in &self.every_step {
            fly.set_rate(neuron, Model::shiu().max_rate()).unwrap();
        }
        fly.readout_mut().log_events(Some(usize::MAX));
        fly.readout_mut().count_neurons(Some(self.neurons));
        fly
    }

    /// Brian2's spikes as (step, neuron), ascending.
    pub fn spikes(&self) -> Vec<(u32, u32)> {
        self.spike_steps
            .iter()
            .copied()
            .zip(self.spike_neurons.iter().copied())
            .collect()
    }

    /// Brian2's spikes per neuron.
    pub fn spike_counts(&self) -> Vec<u32> {
        let mut counts = vec![0; self.neurons];
        for &neuron in &self.spike_neurons {
            counts[neuron as usize] += 1;
        }
        counts
    }
}

/// The spikes a fly has logged, as (step, neuron).
pub fn logged<R: Real>(fly: &Fly<R>) -> Vec<(u32, u32)> {
    let events = fly.readout().events().expect("the fly logs its spikes");
    events
        .steps
        .iter()
        .copied()
        .zip(events.neurons.iter().copied())
        .collect()
}
