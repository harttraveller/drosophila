//! The Rust core of the drosophila project: everything computationally intensive.
//!
//! Modules, lowest first. Each uses only the ones above it.
//!
//! - [`kernel`]: the spiking network. Standard library only.
//! - [`data`]: source tables to a graph file, and loading one.
//!
//! The harness and the simulation follow in later phases of the plan.

pub mod data;
pub mod kernel;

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
