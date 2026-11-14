//! The Rust core of the drosophila project: everything computationally intensive.
//!
//! Modules, lowest first. Each uses only the ones above it.
//!
//! - [`kernel`]: the spiking network. Standard library only.
//! - [`data`]: source tables to a graph file, and loading one.
//! - [`harness`]: a body's channels connected to a brain's neurons, as data.
//! - [`sim`]: a fly as a whole (brain, harness and clock), with recording and
//!   replay. Its body and world follow in a later phase of the plan.

pub mod data;
pub mod harness;
pub mod kernel;
pub mod sim;

/// The version of this crate, as set in the workspace manifest.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_set() {
        assert!(!version().is_empty());
    }
}
