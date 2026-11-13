//! The computational core of the drosophila project.
//!
//! This crate must not depend on Python. The Python package (`python/`) and
//! the desktop app (`tauri/`) each depend on it separately.

/// The version of this crate, as set in its `Cargo.toml`.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_matches_manifest() {
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
    }
}
