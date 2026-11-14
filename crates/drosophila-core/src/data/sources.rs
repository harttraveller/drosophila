//! Reading the source tables: Feather (Arrow IPC) and Parquet files, and hashing
//! them for the manifest.

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use arrow_array::{Array, Int64Array, RecordBatch, StringArray};
use arrow_ipc::reader::FileReader;
use arrow_select::concat::concat_batches;
use parquet::arrow::ProjectionMask;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use sha2::{Digest, Sha256};

use super::container;
use super::error::DataError;
use super::manifest::SourceFile;

/// Rows per batch when reading Parquet. Feather files keep the batches they have.
const BATCH_ROWS: usize = 1 << 16;

fn open(path: &Path) -> Result<File, DataError> {
    File::open(path).map_err(|error| DataError::io(path, error))
}

/// The size and SHA-256 of a source file, for the manifest.
pub(crate) fn describe(role: &str, path: &Path) -> Result<SourceFile, DataError> {
    let mut file = open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    let mut bytes = 0u64;
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| DataError::io(path, error))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        bytes += read as u64;
    }
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    Ok(SourceFile {
        role: role.to_owned(),
        name,
        bytes,
        sha256: container::hex(&hasher.finalize().into()),
    })
}

fn feather_reader(
    path: &Path,
    columns: Option<&[&str]>,
) -> Result<FileReader<BufReader<File>>, DataError> {
    let arrow = |error| DataError::arrow(path, &error);
    let projection = match columns {
        None => None,
        Some(columns) => {
            let schema = FileReader::try_new_buffered(open(path)?, None)
                .map_err(arrow)?
                .schema();
            let indices = columns
                .iter()
                .map(|name| {
                    schema
                        .index_of(name)
                        .map_err(|_| DataError::source(path, format!("no column '{name}'")))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Some(indices)
        }
    };
    FileReader::try_new_buffered(open(path)?, projection).map_err(arrow)
}

/// Reads a whole Feather file as one record batch.
pub(crate) fn read_feather(path: &Path) -> Result<RecordBatch, DataError> {
    let reader = feather_reader(path, None)?;
    let schema = reader.schema();
    let batches = reader
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| DataError::arrow(path, &error))?;
    concat_batches(&schema, &batches).map_err(|error| DataError::arrow(path, &error))
}

/// Calls `visit` with each batch of a Feather file, reading only the named columns.
pub(crate) fn for_each_feather_batch(
    path: &Path,
    columns: &[&str],
    mut visit: impl FnMut(&RecordBatch) -> Result<(), DataError>,
) -> Result<(), DataError> {
    for batch in feather_reader(path, Some(columns))? {
        visit(&batch.map_err(|error| DataError::arrow(path, &error))?)?;
    }
    Ok(())
}

/// Calls `visit` with each batch of a Parquet file, reading only the named columns.
pub(crate) fn for_each_parquet_batch(
    path: &Path,
    columns: &[&str],
    mut visit: impl FnMut(&RecordBatch) -> Result<(), DataError>,
) -> Result<(), DataError> {
    let parquet = |error| DataError::parquet(path, &error);
    let builder = ParquetRecordBatchReaderBuilder::try_new(open(path)?).map_err(parquet)?;
    let schema = builder.schema().clone();
    for name in columns {
        if schema.index_of(name).is_err() {
            return Err(DataError::source(path, format!("no column '{name}'")));
        }
    }
    let mask = ProjectionMask::columns(builder.parquet_schema(), columns.iter().copied());
    let reader = builder
        .with_projection(mask)
        .with_batch_size(BATCH_ROWS)
        .build()
        .map_err(parquet)?;
    for batch in reader {
        visit(&batch.map_err(|error| DataError::arrow(path, &error))?)?;
    }
    Ok(())
}

/// A 64-bit integer column with no missing values, as a slice.
pub(crate) fn int64<'a>(
    path: &Path,
    batch: &'a RecordBatch,
    name: &str,
) -> Result<&'a [i64], DataError> {
    let column = batch
        .column_by_name(name)
        .ok_or_else(|| DataError::source(path, format!("no column '{name}'")))?;
    let values = column
        .as_any()
        .downcast_ref::<Int64Array>()
        .ok_or_else(|| {
            DataError::source(
                path,
                format!(
                    "column '{name}' holds {}, not 64-bit integers",
                    column.data_type()
                ),
            )
        })?;
    if values.null_count() != 0 {
        return Err(DataError::source(
            path,
            format!("column '{name}' has missing values"),
        ));
    }
    Ok(values.values())
}

/// A text column, which may have missing values.
pub(crate) fn text<'a>(
    path: &Path,
    batch: &'a RecordBatch,
    name: &str,
) -> Result<&'a StringArray, DataError> {
    let column = batch
        .column_by_name(name)
        .ok_or_else(|| DataError::source(path, format!("no column '{name}'")))?;
    column
        .as_any()
        .downcast_ref::<StringArray>()
        .ok_or_else(|| {
            DataError::source(
                path,
                format!("column '{name}' holds {}, not text", column.data_type()),
            )
        })
}

/// A map from a dataset's neuron identifiers to row numbers, built once and then
/// queried a few hundred million times: an open-addressing table with linear
/// probing, several times faster here than the standard hash map.
pub(crate) struct IdLookup {
    mask: usize,
    shift: u32,
    keys: Vec<i64>,
    rows: Vec<u32>,
}

const EMPTY: u32 = u32::MAX;

impl IdLookup {
    /// A lookup from each identifier to its position in `ids`.
    ///
    /// Returns the position of a repeated identifier as the error.
    pub(crate) fn new(ids: &[i64]) -> Result<Self, usize> {
        // At most one slot in four is used, so probes stay short.
        let bits = (ids.len().max(1) * 4)
            .next_power_of_two()
            .trailing_zeros()
            .max(4);
        let slots = 1usize << bits;
        let mut lookup = Self {
            mask: slots - 1,
            shift: 64 - bits,
            keys: vec![0; slots],
            rows: vec![EMPTY; slots],
        };
        for (row, &id) in ids.iter().enumerate() {
            let mut slot = lookup.home(id);
            while lookup.rows[slot] != EMPTY {
                if lookup.keys[slot] == id {
                    return Err(row);
                }
                slot = (slot + 1) & lookup.mask;
            }
            lookup.keys[slot] = id;
            lookup.rows[slot] = row as u32;
        }
        Ok(lookup)
    }

    fn home(&self, id: i64) -> usize {
        // Fibonacci hashing: the high bits of a multiplication by 2^64 / phi.
        ((id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> self.shift) as usize
    }

    /// The row of an identifier, if it is one of the neurons.
    #[inline]
    pub(crate) fn get(&self, id: i64) -> Option<u32> {
        let mut slot = self.home(id);
        loop {
            let row = self.rows[slot];
            if row == EMPTY {
                return None;
            }
            if self.keys[slot] == id {
                return Some(row);
            }
            slot = (slot + 1) & self.mask;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up_identifiers() {
        let ids = [10_001, 720_575_940_596_125_868, 0, -5, 1 << 40, 7];
        let lookup = IdLookup::new(&ids).unwrap();
        for (row, &id) in ids.iter().enumerate() {
            assert_eq!(lookup.get(id), Some(row as u32));
        }
        for absent in [1, 10_000, 10_002, -6, i64::MAX, i64::MIN] {
            assert_eq!(lookup.get(absent), None);
        }
    }

    #[test]
    fn handles_many_colliding_identifiers() {
        let ids: Vec<i64> = (0..50_000).map(|i| i * 4_096).collect();
        let lookup = IdLookup::new(&ids).unwrap();
        assert!(
            ids.iter()
                .enumerate()
                .all(|(row, &id)| lookup.get(id) == Some(row as u32))
        );
        assert_eq!(lookup.get(4_095), None);
    }

    #[test]
    fn reports_a_repeated_identifier() {
        assert_eq!(IdLookup::new(&[3, 4, 3]).err(), Some(2));
        assert!(IdLookup::new(&[]).unwrap().get(0).is_none());
    }

    #[test]
    fn describes_a_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("abc.bin");
        std::fs::write(&path, b"abc").unwrap();
        let described = describe("weights", &path).unwrap();
        assert_eq!(described.role, "weights");
        assert_eq!(described.name, "abc.bin");
        assert_eq!(described.bytes, 3);
        assert_eq!(
            described.sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(matches!(
            describe("weights", &directory.path().join("missing")),
            Err(DataError::Io { .. })
        ));
    }
}
