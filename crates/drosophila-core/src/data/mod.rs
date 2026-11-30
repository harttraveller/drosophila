//! From source tables to a graph file, and from a graph file back to memory.
//!
//! A build reads a dataset's published tables, applies a [`GraphPolicy`], and writes
//! one file holding the graph, a table of its neurons, a table of units and a
//! manifest that records every choice and what it removed. [`GraphFile::open`]
//! reads such a file and refuses it if anything in it does not check out, and
//! then adds to its neuron table what the crate itself knows about the dataset's
//! neurons ([`annotations`](eye_columns)).

mod annotations;
pub mod container;
mod edges;
mod error;
mod file;
mod flywire;
mod malecns;
mod manifest;
mod policy;
mod sources;
mod table;
mod units;

pub use annotations::{
    EyeColumn, EyeDirection, OpticColumn, Placed, eye_columns, eye_directions, optic_columns,
};
pub use error::DataError;
pub use file::GraphFile;
pub use flywire::{FlyWireSources, build_flywire};
pub use malecns::{MaleCnsSources, build_malecns};
pub use manifest::{
    EdgeAccount, Manifest, NeuronAccount, RemovedEdges, RemovedNeurons, RoleAccount, SignGroup,
    SourceFile, Tally,
};
pub use policy::{Effect, GraphPolicy, NeuronRule, SignPolicy, SignRule, Transmitter};
pub use table::{Selector, Table};
pub use units::{SUMMARISED, role_of, side_of};
