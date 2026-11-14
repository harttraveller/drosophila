//! The simulation: a fly as a user meets it, and later its body and its world.
//!
//! [`Fly`] is a brain on a graph, a harness and a clock. [`body`] has the body
//! such a fly moves, and [`Creature`] joins the two.
//!
//! A [`Fly`] alone works like this. Each tick it takes the
//! values of every sensor channel and returns the values of every actuator
//! channel. It can be warmed up, calibrated, checkpointed, reset, recorded and
//! replayed.
//!
//! Two types in this crate are called `Fly`. [`crate::kernel::Fly`] is one fly's
//! neurons and nothing else. This module's [`Fly`] owns one of those together
//! with the [`crate::harness::Rig`] that connects it to a body.

pub mod body;
mod creature;
mod fly;
mod recording;

use std::fmt;

pub use body::{Body, Flat, Ground, Mode, Parts, ReducedBody, Shape};
pub use creature::{Creature, QUIET};
pub use fly::{Checkpoint, Fly, Options, Replay};
pub use recording::{Frame, Mark, Recording, What};

use crate::harness::HarnessError;
use crate::kernel::KernelError;

/// Why a simulated fly could not do what was asked.
#[derive(Debug)]
pub enum SimError {
    Harness(HarnessError),
    Kernel(KernelError),
    /// The tick is not a whole number of model steps.
    Tick(String),
    /// A recording can only start on a fly that is new or has just been reset.
    NotFresh,
    /// A recording could not be read, or was made on something else.
    Recording(String),
    /// A replay did not reach the state the recording did.
    Diverged {
        tick: u64,
        expected: String,
        found: String,
    },
}

impl fmt::Display for SimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Harness(error) => write!(f, "{error}"),
            Self::Kernel(error) => write!(f, "{error}"),
            Self::Tick(message) => write!(f, "tick: {message}"),
            Self::NotFresh => write!(
                f,
                "a recording starts on a new fly or straight after a reset; this fly has already run"
            ),
            Self::Recording(message) => write!(f, "recording: {message}"),
            Self::Diverged {
                tick,
                expected,
                found,
            } => write!(
                f,
                "the replay diverged: after tick {tick} the state hash is {found}, the recording has {expected}"
            ),
        }
    }
}

impl std::error::Error for SimError {}

impl From<HarnessError> for SimError {
    fn from(error: HarnessError) -> Self {
        Self::Harness(error)
    }
}

impl From<KernelError> for SimError {
    fn from(error: KernelError) -> Self {
        Self::Kernel(error)
    }
}
