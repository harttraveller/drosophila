//! The harness: what connects a body's channels to a brain's neurons, as data.
//!
//! - [`channels`]: the fixed list of signals a body and a brain exchange.
//! - [`format`]: the harness file. A sense entry says which neurons a channel
//!   drives and how strongly; an action entry says how a channel is read from
//!   neurons. Entries name neurons by unit or by selector, never by identifier.
//! - [`decoder`]: the stateful readouts an action entry can ask for.
//! - [`rig`]: a harness resolved against one graph and bound to one fly. One call
//!   per tick takes sensor values in, advances the brain and gives actuator values
//!   back.
//!
//! Measuring something from the world (how fast an object grows on the retina) is
//! the body's job and is the same for every fly. Connecting that measurement to
//! neurons is the harness's and is a gain into a group of neurons. That keeps a
//! harness a table that can be compared, changed and searched over.

pub mod channels;
pub mod decoder;
pub mod format;
pub mod rig;

use std::fmt;

pub use channels::{Channel, Direction, Layout};
pub use format::{ActionEntry, DecoderSpec, Harness, InputKind, Provenance, SenseEntry, Target};
pub use rig::{Condition, Rig};

use crate::data::DataError;
use crate::kernel::KernelError;

/// Why a harness could not be read, resolved or run.
#[derive(Debug)]
pub enum HarnessError {
    /// The harness file is not valid.
    Format(String),
    /// An entry names a channel or element the channel list does not have, or one
    /// of the wrong direction.
    Channel(String),
    /// An entry's neurons could not be found, or are not as many as it says.
    Target(String),
    /// The wrong number of sensor values was supplied.
    Sensors {
        expected: usize,
        found: usize,
    },
    Kernel(KernelError),
}

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(message) => write!(f, "invalid harness: {message}"),
            Self::Channel(message) => write!(f, "harness channel: {message}"),
            Self::Target(message) => write!(f, "harness neurons: {message}"),
            Self::Sensors { expected, found } => {
                write!(
                    f,
                    "{found} sensor values were given; the channel list has {expected}"
                )
            }
            Self::Kernel(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for HarnessError {}

impl From<KernelError> for HarnessError {
    fn from(error: KernelError) -> Self {
        Self::Kernel(error)
    }
}

impl From<DataError> for HarnessError {
    fn from(error: DataError) -> Self {
        Self::Target(error.to_string())
    }
}
