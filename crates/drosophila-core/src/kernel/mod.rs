//! The spiking network. This module uses nothing outside the standard library.
//!
//! Read in this order:
//!
//! 1. [`model`]: the neuron model and its constants.
//! 2. [`dense`]: the step, written as plainly as possible. It is the reference.
//! 3. [`lazy`]: the same step, skipping neurons that cannot fire. It is what runs.
//! 4. [`fly`]: one fly's state and everything that can be set on it.
//! 5. [`population`]: many flies over one shared graph, one thread each.
//! 6. [`graded`]: neurons that do not spike, for a fly that marks some so.
//!
//! The rest are parts those use: the [`graph`], external [`input`], per-fly weight
//! changes ([`overlay`]), spike [`readout`], random numbers ([`rng`]) and the
//! arithmetic that keeps results the same on every machine ([`exact`], [`real`]).

pub mod brain;
pub mod controls;
pub mod dense;
pub mod exact;
pub mod fly;
pub mod graded;
pub mod graph;
pub(crate) mod hash;
mod input;
pub(crate) mod kinetics;
pub mod lazy;
pub mod model;
pub mod overlay;
pub mod population;
pub mod readout;
pub mod real;
pub mod rng;
mod wire;

use std::fmt;

pub use brain::Brain;
pub use fly::{Fly, Kernel, Network, Stats};
pub use graded::{FieldCompartment, GradedKind, Release};
pub use graph::{Graph, GraphError};
pub use model::Model;
pub use overlay::Overlay;
pub use population::Population;
pub use readout::{Events, Groups, Readout};
pub use real::Real;

/// Why the kernel refused something.
#[derive(Debug, Clone, PartialEq)]
pub enum KernelError {
    /// The model's constants cannot be simulated.
    Model(String),
    /// A neuron index is not below the number of neurons.
    NeuronOutOfRange { neuron: u32, neurons: usize },
    /// An input rate is negative, not a number, or above one event per step.
    Rate { neuron: u32, hz: f64, max: f64 },
    /// A gain is negative or not a finite number.
    Gain { neuron: u32, gain: f64 },
    /// A held current is not a finite number.
    Current { neuron: u32, millivolts: f64 },
    /// The constants of graded release cannot be run, or cannot be changed now.
    Release(String),
    /// A list of input events is out of order, repeated or in the past.
    Event(String),
    /// A weight cannot be held.
    Weight(String),
    /// Groups of neurons could not be built.
    Groups(String),
    /// The spike log reached its limit before this step; take the log and continue.
    EventLogFull { step: u64, limit: usize },
    /// A fly cannot run past about 4.29 billion steps (119 hours at 0.1 ms).
    StepLimit,
    /// A checkpoint is damaged or belongs to another network or kernel.
    Checkpoint(String),
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model(message) => write!(f, "invalid model: {message}"),
            Self::NeuronOutOfRange { neuron, neurons } => {
                write!(f, "neuron {neuron} is out of range for {neurons} neurons")
            }
            Self::Rate { neuron, hz, max } => write!(
                f,
                "a rate of {hz} Hz for neuron {neuron} is not between 0 and {max} Hz"
            ),
            Self::Gain { neuron, gain } => write!(
                f,
                "a gain of {gain} for neuron {neuron} is not a finite number of 0 or more"
            ),
            Self::Current { neuron, millivolts } => write!(
                f,
                "a current of {millivolts} mV for neuron {neuron} is not a finite number"
            ),
            Self::Release(message) => write!(f, "invalid release: {message}"),
            Self::Event(message) => write!(f, "invalid input events: {message}"),
            Self::Weight(message) => write!(f, "invalid weight: {message}"),
            Self::Groups(message) => write!(f, "invalid groups: {message}"),
            Self::EventLogFull { step, limit } => write!(
                f,
                "the spike log holds its limit of {limit} spikes at step {step}; take it to go on"
            ),
            Self::StepLimit => write!(f, "a fly cannot run past 4,290,000,000 steps"),
            Self::Checkpoint(message) => write!(f, "invalid checkpoint: {message}"),
        }
    }
}

impl std::error::Error for KernelError {}
