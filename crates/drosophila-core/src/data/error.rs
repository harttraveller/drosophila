//! The one error type of the data module.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use arrow_schema::ArrowError;
use parquet::errors::ParquetError;

use crate::kernel::GraphError;

/// Why a graph file could not be built or loaded.
#[derive(Debug)]
pub enum DataError {
    /// A file could not be read or written.
    Io { path: PathBuf, source: io::Error },
    /// A source table could not be decoded.
    Decode { path: PathBuf, message: String },
    /// A source table decoded, but its contents are not what the build expects.
    Source { path: PathBuf, message: String },
    /// The build policy is not valid for this dataset.
    Policy(String),
    /// A graph file is damaged, truncated or not a graph file at all.
    Corrupt { path: PathBuf, message: String },
    /// A graph file is intact but written in a format this version cannot read.
    Unsupported { path: PathBuf, message: String },
    /// The edges do not form a valid graph.
    Graph(GraphError),
    /// A selector names a missing column, or does not match what it promises.
    Selector(String),
}

impl DataError {
    pub(crate) fn io(path: &Path, source: io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            source,
        }
    }

    pub(crate) fn arrow(path: &Path, source: &ArrowError) -> Self {
        Self::Decode {
            path: path.to_path_buf(),
            message: source.to_string(),
        }
    }

    pub(crate) fn parquet(path: &Path, source: &ParquetError) -> Self {
        Self::Decode {
            path: path.to_path_buf(),
            message: source.to_string(),
        }
    }

    pub(crate) fn source(path: &Path, message: impl Into<String>) -> Self {
        Self::Source {
            path: path.to_path_buf(),
            message: message.into(),
        }
    }

    pub(crate) fn corrupt(path: &Path, message: impl Into<String>) -> Self {
        Self::Corrupt {
            path: path.to_path_buf(),
            message: message.into(),
        }
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Decode { path, message } => {
                write!(f, "{}: cannot decode: {message}", path.display())
            }
            Self::Source { path, message } => {
                write!(f, "{}: unexpected contents: {message}", path.display())
            }
            Self::Policy(message) => write!(f, "invalid build policy: {message}"),
            Self::Corrupt { path, message } => {
                write!(f, "{}: not a valid graph file: {message}", path.display())
            }
            Self::Unsupported { path, message } => {
                write!(f, "{}: unsupported graph file: {message}", path.display())
            }
            Self::Graph(error) => write!(f, "invalid graph: {error}"),
            Self::Selector(message) => write!(f, "selector: {message}"),
        }
    }
}

impl std::error::Error for DataError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Graph(error) => Some(error),
            _ => None,
        }
    }
}

impl From<GraphError> for DataError {
    fn from(error: GraphError) -> Self {
        Self::Graph(error)
    }
}
