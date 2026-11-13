//! Python bindings for `drosophila-core`, importable as `drosophila.rs`.
//!
//! Keep this crate thin: convert arguments, call the core, convert results.
//! Type stubs for everything exported here live in `python/drosophila/rs.pyi`.

/// The compiled part of the `drosophila` package.
#[pyo3::pymodule]
mod rs {
    use pyo3::prelude::*;

    /// The version of the `drosophila-core` crate this module was built against.
    #[pyfunction]
    fn core_version() -> &'static str {
        drosophila_core::version()
    }
}
