//! The spiking network. This module uses nothing outside the standard library.
//!
//! So far it holds only the graph in memory; the simulation step is phase 2 of the plan.

pub mod graph;

pub use graph::{Graph, GraphError};
