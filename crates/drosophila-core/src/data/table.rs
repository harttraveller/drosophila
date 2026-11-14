//! Tables that travel in a graph file (the neuron table and the unit table), and
//! selectors, which pick rows of a table by the values of its text columns.

use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;
use std::path::Path;
use std::sync::OnceLock;

use arrow_array::{Array, Int64Array, ListArray, RecordBatch, StringArray};
use arrow_ipc::reader::StreamReader;
use arrow_ipc::writer::StreamWriter;
use arrow_schema::DataType;
use arrow_select::concat::concat_batches;
use serde::{Deserialize, Serialize};

use super::error::DataError;

/// Picks rows by exact value: a row matches when, for every column named, its value
/// is one of the values listed. A missing value never matches.
///
/// As JSON a selector is an object of column name to list of values, for example
/// `{"side":["L"],"type":["LB3b","LB3c"]}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Selector(pub BTreeMap<String, Vec<String>>);

impl Selector {
    /// A selector from `(column, values)` pairs.
    pub fn new<C, V>(clauses: impl IntoIterator<Item = (C, Vec<V>)>) -> Self
    where
        C: Into<String>,
        V: Into<String>,
    {
        Self(
            clauses
                .into_iter()
                .map(|(column, values)| {
                    (column.into(), values.into_iter().map(Into::into).collect())
                })
                .collect(),
        )
    }

    /// Reads a selector from its JSON form.
    pub fn from_json(json: &str) -> Result<Self, DataError> {
        serde_json::from_str(json)
            .map_err(|error| DataError::Selector(format!("cannot parse '{json}': {error}")))
    }

    /// The JSON form: columns in alphabetical order, values in the order given.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("selector serialises")
    }
}

/// For one text column: the rows holding each value, ascending.
type ColumnIndex = HashMap<String, Vec<u32>>;

/// A table of equal-length named columns, held as one Arrow record batch.
#[derive(Debug)]
pub struct Table {
    batch: RecordBatch,
    indexes: Vec<OnceLock<ColumnIndex>>,
}

impl Table {
    /// Wraps a record batch.
    pub fn new(batch: RecordBatch) -> Self {
        let indexes = (0..batch.num_columns()).map(|_| OnceLock::new()).collect();
        Self { batch, indexes }
    }

    /// Decodes a table from the Arrow IPC stream format. `path` and `what` are only
    /// used in error messages.
    /// The same table with one more text column, or with the column of that
    /// name replaced. One value per row; `None` is a missing value.
    pub fn with_text_column(
        &self,
        name: &str,
        values: Vec<Option<String>>,
    ) -> Result<Self, DataError> {
        if values.len() != self.batch.num_rows() {
            return Err(DataError::Selector(format!(
                "column '{name}' has {} values for a table of {} rows",
                values.len(),
                self.batch.num_rows()
            )));
        }
        let column: arrow_array::ArrayRef = std::sync::Arc::new(StringArray::from(values));
        let field = arrow_schema::Field::new(name, DataType::Utf8, true);
        let mut fields: Vec<arrow_schema::FieldRef> =
            self.batch.schema().fields().iter().cloned().collect();
        let mut columns = self.batch.columns().to_vec();
        match fields.iter().position(|known| known.name() == name) {
            Some(position) => {
                fields[position] = std::sync::Arc::new(field);
                columns[position] = column;
            }
            None => {
                fields.push(std::sync::Arc::new(field));
                columns.push(column);
            }
        }
        let schema = std::sync::Arc::new(arrow_schema::Schema::new(fields));
        let batch = RecordBatch::try_new(schema, columns)
            .map_err(|error| DataError::Selector(format!("column '{name}': {error}")))?;
        Ok(Self::new(batch))
    }

    pub fn from_ipc(path: &Path, what: &str, bytes: &[u8]) -> Result<Self, DataError> {
        let corrupt =
            |message: String| DataError::corrupt(path, format!("the {what} table: {message}"));
        let reader = StreamReader::try_new(Cursor::new(bytes), None)
            .map_err(|error| corrupt(error.to_string()))?;
        let schema = reader.schema();
        let batches = reader
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| corrupt(error.to_string()))?;
        let batch =
            concat_batches(&schema, &batches).map_err(|error| corrupt(error.to_string()))?;
        Ok(Self::new(batch))
    }

    /// Encodes the table in the Arrow IPC stream format, uncompressed, as one batch.
    pub fn to_ipc(&self) -> Vec<u8> {
        let mut writer = StreamWriter::try_new(Vec::new(), &self.batch.schema())
            .expect("an in-memory IPC stream can be started");
        writer
            .write(&self.batch)
            .expect("a record batch can be written to memory");
        writer
            .into_inner()
            .expect("an in-memory IPC stream can be finished")
    }

    /// The number of rows.
    pub fn len(&self) -> usize {
        self.batch.num_rows()
    }

    /// Whether the table has no rows.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The underlying record batch.
    pub fn batch(&self) -> &RecordBatch {
        &self.batch
    }

    /// The column names, in order.
    pub fn column_names(&self) -> Vec<String> {
        self.batch
            .schema()
            .fields()
            .iter()
            .map(|field| field.name().clone())
            .collect()
    }

    /// Whether the table has a column of this name.
    pub fn has_column(&self, name: &str) -> bool {
        self.batch.schema().index_of(name).is_ok()
    }

    /// A text column by name. Fails if there is no such column or it is not text.
    pub fn strings(&self, name: &str) -> Result<&StringArray, DataError> {
        self.text_column(name).map(|(_, column)| column)
    }

    /// A column of points in space by name: three whole numbers per row, or `None`
    /// where the row has no value. MaleCNS stores positions this way, as voxel
    /// coordinates (`somaLocation` is where a neuron's cell body is).
    ///
    /// Fails if there is no such column, if it is not a list of 64-bit integers, or
    /// if a row that has a value does not have exactly three numbers.
    pub fn points(&self, name: &str) -> Result<Vec<Option<[i64; 3]>>, DataError> {
        let index = self.batch.schema().index_of(name).map_err(|_| {
            DataError::Selector(format!(
                "no column '{name}'; the table has: {}",
                self.column_names().join(", ")
            ))
        })?;
        let column = self.batch.column(index);
        let not_points = || {
            DataError::Selector(format!(
                "column '{name}' holds {}, not lists of 64-bit integers",
                column.data_type()
            ))
        };
        let lists = column
            .as_any()
            .downcast_ref::<ListArray>()
            .ok_or_else(not_points)?;
        let values = lists
            .values()
            .as_any()
            .downcast_ref::<Int64Array>()
            .ok_or_else(not_points)?;
        let offsets = lists.value_offsets();
        (0..lists.len())
            .map(|row| {
                if lists.is_null(row) {
                    return Ok(None);
                }
                let (start, end) = (offsets[row] as usize, offsets[row + 1] as usize);
                let complete = end - start == 3 && (start..end).all(|at| values.is_valid(at));
                if !complete {
                    return Err(DataError::Selector(format!(
                        "column '{name}', row {row}: a point needs exactly three numbers"
                    )));
                }
                Ok(Some([
                    values.value(start),
                    values.value(start + 1),
                    values.value(start + 2),
                ]))
            })
            .collect()
    }

    fn text_column(&self, name: &str) -> Result<(usize, &StringArray), DataError> {
        let index = self.batch.schema().index_of(name).map_err(|_| {
            DataError::Selector(format!(
                "no column '{name}'; the table has: {}",
                self.column_names().join(", ")
            ))
        })?;
        let column = self.batch.column(index);
        let strings = column
            .as_any()
            .downcast_ref::<StringArray>()
            .ok_or_else(|| {
                DataError::Selector(format!(
                    "column '{name}' holds {}, not text",
                    column.data_type()
                ))
            })?;
        Ok((index, strings))
    }

    fn index(&self, position: usize, column: &StringArray) -> &ColumnIndex {
        self.indexes[position].get_or_init(|| {
            let mut index = ColumnIndex::new();
            for (row, value) in column.iter().enumerate() {
                if let Some(value) = value {
                    index.entry(value.to_owned()).or_default().push(row as u32);
                }
            }
            index
        })
    }

    /// The rows a selector matches, ascending. An empty result is not an error here;
    /// callers that need neurons use [`Table::select_exactly`] or check for it.
    ///
    /// Fails if the selector is empty, lists no values for a column, or names a
    /// column that is missing or not text.
    pub fn select(&self, selector: &Selector) -> Result<Vec<u32>, DataError> {
        if selector.0.is_empty() {
            return Err(DataError::Selector("it names no column".to_owned()));
        }
        // Start from the clause that matches the fewest rows, then test the others
        // row by row. Units have a few neurons each, so this stays cheap even when
        // another clause matches most of the table.
        let mut clauses = Vec::with_capacity(selector.0.len());
        for (name, values) in &selector.0 {
            if values.is_empty() {
                return Err(DataError::Selector(format!(
                    "it lists no value for column '{name}'"
                )));
            }
            let (position, column) = self.text_column(name)?;
            let index = self.index(position, column);
            let size: usize = values
                .iter()
                .map(|value| index.get(value).map_or(0, Vec::len))
                .sum();
            clauses.push((size, column, index, values));
        }
        clauses.sort_by_key(|&(size, ..)| size);

        let (_, _, index, values) = clauses[0];
        let mut rows: Vec<u32> = values
            .iter()
            .filter_map(|value| index.get(value))
            .flatten()
            .copied()
            .collect();
        rows.sort_unstable();
        rows.dedup();
        for &(_, column, _, values) in &clauses[1..] {
            rows.retain(|&row| {
                let row = row as usize;
                column.is_valid(row) && values.iter().any(|value| value == column.value(row))
            });
        }
        Ok(rows)
    }

    /// The rows a selector matches, which must number exactly `count`.
    ///
    /// This is how a unit is resolved: a selector that silently matches nothing, or
    /// a different number of neurons than when it was written, is refused.
    pub fn select_exactly(&self, selector: &Selector, count: usize) -> Result<Vec<u32>, DataError> {
        let rows = self.select(selector)?;
        if rows.len() == count {
            Ok(rows)
        } else {
            Err(DataError::Selector(format!(
                "{} matches {} rows, expected {count}",
                selector.to_json(),
                rows.len()
            )))
        }
    }

    /// Whether the column at this position holds text.
    pub(crate) fn is_text(&self, name: &str) -> bool {
        self.batch
            .schema()
            .field_with_name(name)
            .is_ok_and(|field| field.data_type() == &DataType::Utf8)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use arrow_array::{ArrayRef, Int64Array};

    use super::*;

    fn table() -> Table {
        let kind: ArrayRef = Arc::new(StringArray::from(vec![
            Some("a"),
            Some("b"),
            None,
            Some("a"),
            Some("c"),
            Some("a"),
        ]));
        let side: ArrayRef = Arc::new(StringArray::from(vec![
            Some("L"),
            Some("L"),
            Some("L"),
            Some("R"),
            None,
            Some("L"),
        ]));
        let id: ArrayRef = Arc::new(Int64Array::from(vec![10, 11, 12, 13, 14, 15]));
        Table::new(
            RecordBatch::try_from_iter([("kind", kind), ("side", side), ("id", id)]).unwrap(),
        )
    }

    fn select(table: &Table, clauses: &[(&str, &[&str])]) -> Result<Vec<u32>, DataError> {
        let selector = Selector::new(
            clauses
                .iter()
                .map(|&(column, values)| (column, values.to_vec())),
        );
        table.select(&selector)
    }

    #[test]
    fn reads_a_column_of_points() {
        use arrow_array::types::Int64Type;
        let lists = |rows: Vec<Option<Vec<Option<i64>>>>| -> ArrayRef {
            Arc::new(ListArray::from_iter_primitive::<Int64Type, _, _>(rows))
        };
        let table = |column: ArrayRef| {
            let id: ArrayRef = Arc::new(Int64Array::from(vec![1, 2, 3]));
            Table::new(RecordBatch::try_from_iter([("id", id), ("at", column)]).unwrap())
        };
        let good = table(lists(vec![
            Some(vec![Some(10), Some(-20), Some(30)]),
            None,
            Some(vec![Some(1), Some(2), Some(3)]),
        ]));
        assert_eq!(
            good.points("at").unwrap(),
            [Some([10, -20, 30]), None, Some([1, 2, 3])]
        );

        let message =
            |result: Result<Vec<Option<[i64; 3]>>, DataError>| result.unwrap_err().to_string();
        assert!(message(good.points("nowhere")).contains("no column 'nowhere'"));
        assert!(message(good.points("id")).contains("not lists of 64-bit integers"));
        let short = table(lists(vec![Some(vec![Some(1), Some(2)]), None, None]));
        assert!(message(short.points("at")).contains("row 0: a point needs exactly three"));
        let holed = table(lists(vec![None, Some(vec![Some(1), None, Some(3)]), None]));
        assert!(message(holed.points("at")).contains("row 1"));
    }

    #[test]
    fn selects_by_one_or_more_columns() {
        let table = table();
        assert_eq!(select(&table, &[("kind", &["a"])]).unwrap(), [0, 3, 5]);
        assert_eq!(
            select(&table, &[("kind", &["c", "a"])]).unwrap(),
            [0, 3, 4, 5]
        );
        assert_eq!(
            select(&table, &[("kind", &["a"]), ("side", &["L"])]).unwrap(),
            [0, 5]
        );
        // A missing value never matches: row 2 has no kind, row 4 has no side.
        assert_eq!(
            select(&table, &[("side", &["L", "R"])]).unwrap(),
            [0, 1, 2, 3, 5]
        );
        assert_eq!(
            select(&table, &[("kind", &["c"]), ("side", &["L", "R"])]).unwrap(),
            [] as [u32; 0]
        );
        assert_eq!(
            select(&table, &[("kind", &["zzz"])]).unwrap(),
            [] as [u32; 0]
        );
        // A value listed twice does not duplicate rows.
        assert_eq!(select(&table, &[("kind", &["b", "b"])]).unwrap(), [1]);
    }

    #[test]
    fn refuses_selectors_that_cannot_be_evaluated() {
        let table = table();
        assert!(table.select(&Selector(BTreeMap::new())).is_err());
        assert!(select(&table, &[("kind", &[])]).is_err());
        assert!(select(&table, &[("missing", &["a"])]).is_err());
        assert!(select(&table, &[("id", &["10"])]).is_err());
    }

    #[test]
    fn enforces_the_expected_count() {
        let table = table();
        let selector = Selector::new([("kind", vec!["a"])]);
        assert_eq!(table.select_exactly(&selector, 3).unwrap(), [0, 3, 5]);
        let error = table.select_exactly(&selector, 2).unwrap_err().to_string();
        assert!(error.contains("matches 3 rows, expected 2"), "{error}");
    }

    #[test]
    fn selectors_round_trip_through_json() {
        let selector = Selector::new([("type", vec!["LB3b", "LB3c"]), ("side", vec!["L"])]);
        let json = selector.to_json();
        assert_eq!(json, r#"{"side":["L"],"type":["LB3b","LB3c"]}"#);
        assert_eq!(Selector::from_json(&json).unwrap(), selector);
        assert!(Selector::from_json("[1]").is_err());
    }

    #[test]
    fn tables_round_trip_through_ipc() {
        let table = table();
        let bytes = table.to_ipc();
        assert_eq!(bytes, table.to_ipc(), "encoding is deterministic");
        let back = Table::from_ipc(Path::new("x"), "test", &bytes).unwrap();
        assert_eq!(back.batch(), table.batch());
        assert_eq!(back.column_names(), ["kind", "side", "id"]);
        assert!(back.is_text("kind") && !back.is_text("id") && !back.is_text("nope"));
        assert!(Table::from_ipc(Path::new("x"), "test", &bytes[..40]).is_err());
    }
}
