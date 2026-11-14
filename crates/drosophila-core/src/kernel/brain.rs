//! The small interface the rest of the system uses a brain through.
//!
//! The harness and the simulation set input, advance, and read spikes. They do not
//! know which neuron model is behind that. The Shiu kernel in this module is one
//! implementation; a model with graded neurons or a rhythm generator can be another
//! without changes above it.

use super::KernelError;
use super::fly::Fly;
use super::readout::Readout;
use super::real::Real;

/// One fly's nervous system, as seen from outside.
pub trait Brain: Send {
    /// The number of neurons, which index every other method.
    fn neuron_count(&self) -> usize;

    /// The length of one step in milliseconds.
    fn dt(&self) -> f64;

    /// The number of steps completed.
    fn step(&self) -> u64;

    /// Sets the rate of input events to a neuron, in events per second.
    fn set_rate(&mut self, neuron: u32, hz: f64) -> Result<(), KernelError>;

    /// Sets a factor on how strongly a neuron responds to the others. 1 is neutral.
    fn set_gain(&mut self, neuron: u32, gain: f64) -> Result<(), KernelError>;

    /// Advances by a number of steps.
    fn advance(&mut self, steps: u64) -> Result<(), KernelError>;

    /// The spike counters and the spike log.
    fn readout(&self) -> &Readout;

    fn readout_mut(&mut self) -> &mut Readout;

    /// Returns to the starting state.
    fn reset(&mut self);

    /// Everything that decides what happens next, as bytes.
    fn checkpoint(&self) -> Vec<u8>;

    /// Returns to a checkpointed state.
    fn restore(&mut self, checkpoint: &[u8]) -> Result<(), KernelError>;
}

impl<R: Real> Brain for Fly<R> {
    fn neuron_count(&self) -> usize {
        Fly::neuron_count(self)
    }

    fn dt(&self) -> f64 {
        self.network().model().dt
    }

    fn step(&self) -> u64 {
        Fly::step(self)
    }

    fn set_rate(&mut self, neuron: u32, hz: f64) -> Result<(), KernelError> {
        Fly::drive(self, neuron, hz)
    }

    fn set_gain(&mut self, neuron: u32, gain: f64) -> Result<(), KernelError> {
        Fly::set_gain(self, neuron, gain)
    }

    fn advance(&mut self, steps: u64) -> Result<(), KernelError> {
        Fly::advance(self, steps)
    }

    fn readout(&self) -> &Readout {
        Fly::readout(self)
    }

    fn readout_mut(&mut self) -> &mut Readout {
        Fly::readout_mut(self)
    }

    fn reset(&mut self) {
        Fly::reset(self);
    }

    fn checkpoint(&self) -> Vec<u8> {
        Fly::checkpoint(self)
    }

    fn restore(&mut self, checkpoint: &[u8]) -> Result<(), KernelError> {
        Fly::restore(self, checkpoint)
    }
}
