//! Annotation sets the crate carries: what is known about a dataset's neurons
//! that the dataset's own annotation table does not say.
//!
//! A set is a small table in this crate, written from a published source by a
//! tool and never by hand. When a graph file of the dataset is opened, each set
//! becomes one more text column of its neuron table in memory, so that a
//! harness or an experiment can pick neurons by it as by any other column. The
//! graph file itself is not changed, and neither is its identity.
//!
//! There is one set so far.
//!
//! **`eye_column`**, for MaleCNS: which column of the medulla a neuron belongs
//! to, as `hex1_hex2` with two digits each (`12_07`), for the L1, R7 and R8
//! neurons the dataset's authors assigned to columns (Berg et al. 2025,
//! supplementary table of optic column assignments). A column takes its input
//! from one ommatidium, so for R7 and R8 this is the facet of the eye the
//! photoreceptor sits behind. The outer photoreceptors, R1 to R6, are not in
//! the source and have no value (open question Q023). Together with the
//! neuron's `side` it names one ommatidium.

/// The eye columns of MaleCNS, written by `uv run validate columns`.
const MALECNS_EYE_COLUMNS: &str = include_str!("../../annotations/eye-columns-malecns-v1.0.csv");

/// One column of a medulla, and so one ommatidium of the eye on that side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EyeColumn {
    /// `true` for the left eye.
    pub left: bool,
    /// The two hex coordinates the dataset gives the column.
    pub hex1: u8,
    pub hex2: u8,
    /// The authors' label: `pale`, `yellow1`, `yellow2`, `DRA` (the dorsal rim),
    /// `edge` or `unclear`.
    pub kind: String,
    /// The neurons assigned to it, where the authors found one.
    pub l1: Option<u64>,
    pub r7: Option<u64>,
    pub r8: Option<u64>,
}

impl EyeColumn {
    /// The column's name within its side: `12_07`.
    pub fn name(&self) -> String {
        format!("{:02}_{:02}", self.hex1, self.hex2)
    }
}

/// The eye columns the crate carries for a dataset, right eye first and then
/// left, each in ascending order of its coordinates. `None` for a dataset it
/// has none for.
pub fn eye_columns(dataset: &str) -> Option<Vec<EyeColumn>> {
    (dataset == "malecns-v1.0").then(|| parse(MALECNS_EYE_COLUMNS))
}

fn parse(text: &str) -> Vec<EyeColumn> {
    let body = |cell: &str| (!cell.is_empty()).then(|| cell.parse().expect("a body ID"));
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("side,") && !line.is_empty())
        .map(|line| {
            let cells: Vec<&str> = line.split(',').collect();
            assert_eq!(cells.len(), 7, "the table has seven columns: {line}");
            EyeColumn {
                left: cells[0] == "L",
                hex1: cells[1].parse().expect("a hex coordinate"),
                hex2: cells[2].parse().expect("a hex coordinate"),
                kind: cells[3].to_owned(),
                l1: body(cells[4]),
                r7: body(cells[5]),
                r8: body(cells[6]),
            }
        })
        .collect()
}

/// The text columns to add to a dataset's neuron table: for each, its name and
/// one value per neuron, in the order of `body_ids`, which ascend.
pub(crate) fn columns(dataset: &str, body_ids: &[u64]) -> Vec<(&'static str, Vec<Option<String>>)> {
    let Some(eye) = eye_columns(dataset) else {
        return Vec::new();
    };
    let mut values = vec![None; body_ids.len()];
    for column in &eye {
        for body in [column.l1, column.r7, column.r8].into_iter().flatten() {
            // A neuron the build left out of the graph is not in the table.
            if let Ok(row) = body_ids.binary_search(&body) {
                values[row] = Some(column.name());
            }
        }
    }
    vec![("eye_column", values)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_malecns_eye_columns_are_the_published_ones() {
        let columns = eye_columns("malecns-v1.0").unwrap();
        let (left, right): (Vec<_>, Vec<_>) = columns.iter().partition(|column| column.left);
        assert_eq!((right.len(), left.len()), (892, 880));
        // Photoreceptors found in most columns, on both sides.
        let with = |side: &[&EyeColumn], pick: fn(&EyeColumn) -> Option<u64>| {
            side.iter().filter(|column| pick(column).is_some()).count()
        };
        assert_eq!((with(&right, |c| c.r7), with(&right, |c| c.r8)), (691, 704));
        assert_eq!((with(&left, |c| c.r7), with(&left, |c| c.r8)), (608, 625));
        assert!(
            columns
                .iter()
                .all(|c| (1..=36).contains(&c.hex1) && (1..=39).contains(&c.hex2))
        );
        assert_eq!(right[0].name(), "01_07");
        // The dorsal rim is where the two coordinates are both large.
        let rim: Vec<u32> = right
            .iter()
            .filter(|column| column.kind == "DRA")
            .map(|column| u32::from(column.hex1) + u32::from(column.hex2))
            .collect();
        assert_eq!(rim.len(), 42);
        assert!(rim.iter().sum::<u32>() / 42 > 55);
        assert!(eye_columns("test-v1").is_none());

        // As a column of a neuron table: a value for the neurons listed that
        // are in the table, and none for the rest.
        let listed = right.iter().find_map(|column| column.r7).unwrap();
        let ids = [1, listed, u64::MAX];
        let added = super::columns("malecns-v1.0", &ids);
        assert_eq!(added[0].0, "eye_column");
        assert!(added[0].1[0].is_none() && added[0].1[2].is_none());
        assert_eq!(added[0].1[1].as_deref().map(str::len), Some(5));
        assert!(super::columns("flywire-v783", &ids).is_empty());
    }
}
