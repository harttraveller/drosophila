//! Python bindings for `drosophila-core`, built by maturin as `drosophila.rs`.
//!
//! The bindings are thin: every function converts its arguments, releases the
//! interpreter lock, calls the core and converts the result. Policies and manifests
//! cross the boundary as JSON text, so Python sees exactly what a graph file stores.
//!
//! This file binds the data module. The kernel's bindings are in `brain.rs`.

mod brain;
mod harness;
mod sim;

use drosophila_core::data::{self, GraphPolicy};
use pyo3::exceptions::{PyException, PyOSError, PyValueError};
use pyo3::prelude::*;

pyo3::create_exception!(
    drosophila.rs,
    DataError,
    PyException,
    "A source table or a graph file is not what it should be."
);

fn to_python(error: data::DataError) -> PyErr {
    let message = error.to_string();
    match error {
        data::DataError::Io { .. } => PyOSError::new_err(message),
        data::DataError::Policy(_) | data::DataError::Selector(_) => PyValueError::new_err(message),
        _ => DataError::new_err(message),
    }
}

fn parse_policy(json: &str) -> PyResult<GraphPolicy> {
    serde_json::from_str(json)
        .map_err(|error| PyValueError::new_err(format!("invalid build policy: {error}")))
}

fn to_json(policy: &GraphPolicy) -> String {
    serde_json::to_string(policy).expect("a policy serialises")
}

#[pymodule]
mod rs {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::Arc;

    use drosophila_core::data::{self, FlyWireSources, GraphPolicy, MaleCnsSources, Selector};
    use pyo3::exceptions::{PyIndexError, PyValueError};
    use pyo3::prelude::*;
    use pyo3::types::PyBytes;

    use super::{parse_policy, to_json, to_python};

    #[pymodule_export]
    use super::DataError;
    #[pymodule_export]
    use super::brain::{Graph, Population, SpikeLogFull, input_events, shiu_model};
    #[pymodule_export]
    use super::harness::{
        Rig, channel_values, channels, channels_version, conditions, control_graph, harness_id,
    };
    #[pymodule_export]
    use super::sim::{Fly, FlyCheckpoint, ReplayDiverged};

    /// The version of the `drosophila-core` crate this module was built against.
    #[pyfunction]
    fn core_version() -> &'static str {
        drosophila_core::version()
    }

    /// The names of the built-in sign policies.
    #[pyfunction]
    fn sign_policies() -> Vec<&'static str> {
        data::SignPolicy::NAMES.to_vec()
    }

    /// A MaleCNS build policy with a built-in sign policy, as JSON.
    #[pyfunction]
    #[pyo3(signature = (sign="shiu", *, min_contacts=1, self_connections=true))]
    fn malecns_policy(sign: &str, min_contacts: u32, self_connections: bool) -> PyResult<String> {
        let sign = data::SignPolicy::named(sign).ok_or_else(|| {
            PyValueError::new_err(format!(
                "unknown sign policy '{sign}'; built in: {}",
                data::SignPolicy::NAMES.join(", ")
            ))
        })?;
        Ok(to_json(&GraphPolicy {
            min_contacts,
            self_connections,
            ..GraphPolicy::malecns(sign)
        }))
    }

    /// A FlyWire build policy, as JSON. The defaults give the graph as published.
    #[pyfunction]
    #[pyo3(signature = (*, min_contacts=1, self_connections=true))]
    fn flywire_policy(min_contacts: u32, self_connections: bool) -> String {
        to_json(&GraphPolicy {
            min_contacts,
            self_connections,
            ..GraphPolicy::flywire()
        })
    }

    /// A report of a build for people, from a manifest given as JSON.
    #[pyfunction]
    fn manifest_summary(manifest: &str) -> PyResult<String> {
        data::Manifest::from_json(manifest)
            .map(|manifest| manifest.summary())
            .map_err(|error| PyValueError::new_err(format!("invalid manifest: {error}")))
    }

    /// The short name of a policy given as JSON, used in graph file names.
    #[pyfunction]
    fn policy_label(policy: &str) -> PyResult<String> {
        Ok(parse_policy(policy)?.label())
    }

    /// Builds a MaleCNS graph file and returns its manifest as JSON.
    #[pyfunction]
    fn build_malecns(
        py: Python<'_>,
        dataset: &str,
        weights: PathBuf,
        annotations: PathBuf,
        transmitters: PathBuf,
        output: PathBuf,
        policy: &str,
    ) -> PyResult<String> {
        let policy = parse_policy(policy)?;
        let sources = MaleCnsSources {
            weights,
            annotations,
            transmitters,
        };
        py.detach(|| data::build_malecns(dataset, &sources, &policy, &output))
            .map(|manifest| manifest.to_json())
            .map_err(to_python)
    }

    /// Builds a FlyWire graph file and returns its manifest as JSON.
    #[pyfunction]
    fn build_flywire(
        py: Python<'_>,
        dataset: &str,
        neurons: PathBuf,
        connectivity: PathBuf,
        output: PathBuf,
        policy: &str,
    ) -> PyResult<String> {
        let policy = parse_policy(policy)?;
        let sources = FlyWireSources {
            neurons,
            connectivity,
        };
        py.detach(|| data::build_flywire(dataset, &sources, &policy, &output))
            .map(|manifest| manifest.to_json())
            .map_err(to_python)
    }

    /// A graph file loaded into memory with every check passed.
    #[pyclass(frozen, module = "drosophila.rs")]
    pub struct GraphFile {
        inner: data::GraphFile,
    }

    impl GraphFile {
        /// The loaded file, for the other bindings.
        pub(crate) fn core(&self) -> &data::GraphFile {
            &self.inner
        }
    }

    fn text_column(table: &data::Table, column: &str) -> PyResult<Vec<Option<String>>> {
        let values = table.strings(column).map_err(to_python)?;
        Ok(values
            .iter()
            .map(|value| value.map(str::to_owned))
            .collect())
    }

    #[pymethods]
    impl GraphFile {
        /// Reads and verifies a graph file. Raises `DataError` if it is damaged.
        #[staticmethod]
        fn open(py: Python<'_>, path: PathBuf) -> PyResult<Self> {
            py.detach(|| data::GraphFile::open(&path))
                .map(|inner| Self { inner })
                .map_err(to_python)
        }

        /// The file's content hash as 64 hexadecimal digits.
        #[getter]
        fn id(&self) -> String {
            self.inner.id()
        }

        #[getter]
        fn neuron_count(&self) -> usize {
            self.inner.graph().neuron_count()
        }

        #[getter]
        fn edge_count(&self) -> usize {
            self.inner.graph().edge_count()
        }

        /// The number of synaptic contacts over all edges.
        #[getter]
        fn contact_count(&self) -> u64 {
            self.inner.graph().contact_count()
        }

        /// The graph of fast edges, which the spiking model runs on. It is shared
        /// with the file, not copied.
        fn graph(&self) -> Graph {
            Graph {
                inner: Arc::clone(self.inner.graph()),
            }
        }

        /// The modulatory edges as a graph over the same neurons. Every count is
        /// positive: the file records where they go, not what they do.
        fn modulatory_graph(&self) -> Graph {
            Graph {
                inner: Arc::clone(self.inner.modulatory()),
            }
        }

        /// The number of modulatory edges: the connections of neurons whose effect
        /// is slow, which the file keeps apart from the graph.
        #[getter]
        fn modulatory_edge_count(&self) -> usize {
            self.inner.modulatory().edge_count()
        }

        /// The number of synaptic contacts over all modulatory edges.
        #[getter]
        fn modulatory_contact_count(&self) -> u64 {
            self.inner.modulatory().contact_count()
        }

        /// The manifest as JSON, exactly as stored in the file.
        #[getter]
        fn manifest(&self) -> String {
            self.inner.manifest().to_json()
        }

        /// The dataset's identifier of each neuron, in graph order.
        fn body_ids(&self) -> Vec<u64> {
            self.inner.body_ids().to_vec()
        }

        /// The column names of the neuron table.
        fn neuron_columns(&self) -> Vec<String> {
            self.inner.neurons().column_names()
        }

        /// A text column of the neuron table, one value per neuron.
        fn neuron_text(&self, column: &str) -> PyResult<Vec<Option<String>>> {
            text_column(self.inner.neurons(), column)
        }

        /// A column of points of the neuron table (MaleCNS: `somaLocation`, where a
        /// neuron's cell body is, in voxels) as three little-endian `f64` per neuron:
        /// x, y, z. A neuron without a value has three NaN.
        fn neuron_points<'py>(
            &self,
            py: Python<'py>,
            column: &str,
        ) -> PyResult<Bound<'py, PyBytes>> {
            let points = self.inner.neurons().points(column).map_err(to_python)?;
            let mut bytes = Vec::with_capacity(points.len() * 24);
            for point in points {
                for axis in 0..3 {
                    let value = point.map_or(f64::NAN, |point| point[axis] as f64);
                    bytes.extend_from_slice(&value.to_le_bytes());
                }
            }
            Ok(PyBytes::new(py, &bytes))
        }

        /// The number of units.
        #[getter]
        fn unit_count(&self) -> usize {
            self.inner.units().len()
        }

        /// The column names of the unit table.
        fn unit_columns(&self) -> Vec<String> {
            self.inner.units().column_names()
        }

        /// A text column of the unit table, one value per unit.
        fn unit_text(&self, column: &str) -> PyResult<Vec<Option<String>>> {
            text_column(self.inner.units(), column)
        }

        /// The rows of the neurons a selector matches, ascending. With `count`, the
        /// selector must match exactly that many neurons.
        #[pyo3(signature = (r#where, count=None))]
        fn select(
            &self,
            r#where: BTreeMap<String, Vec<String>>,
            count: Option<usize>,
        ) -> PyResult<Vec<u32>> {
            let selector = Selector(r#where);
            let neurons = self.inner.neurons();
            match count {
                Some(count) => neurons.select_exactly(&selector, count),
                None => neurons.select(&selector),
            }
            .map_err(to_python)
        }

        /// The targets and signed contact counts of the edges leaving a neuron.
        fn out_edges(&self, neuron: u32) -> PyResult<(Vec<u32>, Vec<i16>)> {
            row(self.inner.graph(), neuron)
        }

        /// The targets and contact counts of the modulatory edges leaving a neuron.
        /// The counts have no sign.
        fn modulatory_out_edges(&self, neuron: u32) -> PyResult<(Vec<u32>, Vec<i16>)> {
            row(self.inner.modulatory(), neuron)
        }
    }

    fn row(graph: &drosophila_core::kernel::Graph, neuron: u32) -> PyResult<(Vec<u32>, Vec<i16>)> {
        if neuron as usize >= graph.neuron_count() {
            return Err(PyIndexError::new_err(format!(
                "neuron {neuron} is out of range for {} neurons",
                graph.neuron_count()
            )));
        }
        let (targets, counts) = graph.out_edges(neuron);
        Ok((targets.to_vec(), counts.to_vec()))
    }
}
