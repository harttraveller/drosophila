//! Annotation sets the crate carries: what is known about a dataset's neurons
//! that the dataset's own annotation table does not say.
//!
//! A set is a small table in this crate, written from a published source by a
//! tool and never by hand. When a graph file of the dataset is opened, each set
//! becomes one more text column of its neuron table in memory, so that a
//! harness or an experiment can pick neurons by it as by any other column. The
//! graph file itself is not changed, and neither is its identity.
//!
//! There are two sets, both for MaleCNS and both about the eye.
//!
//! **`eye_column`**, for MaleCNS: which column of the medulla a neuron belongs
//! to, as `hex1_hex2` with two digits each (`12_07`), for the L1, R7 and R8
//! neurons the dataset's authors assigned to columns (Berg et al. 2025,
//! supplementary table of optic column assignments). A column takes its input
//! from one ommatidium, so for R7 and R8 this is the facet of the eye the
//! photoreceptor sits behind. The outer photoreceptors, R1 to R6, are not in
//! the source and have no value (open question Q023). Together with the
//! neuron's `side` it names one ommatidium.
//!
//! **`optic_column`**, for MaleCNS: the same name of a column, for every neuron
//! that can be given one, on three grounds of different standing
//! ([`Placed`]): the dataset's own annotation of fifteen cell types of the
//! lamina and medulla, the spreadsheet's R7 and R8, and, for an outer
//! photoreceptor, this project's inference from where its contacts go. With it
//! comes **`outer_photoreceptors`**: how many outer photoreceptors the
//! neuron's column has in the dataset, as text (`0` to `11`; a whole column of
//! the fly has six). `vault/design/outer photoreceptors.md` says what they are
//! for. `eye_column` is kept as it was, so that what picks neurons by it picks
//! what it did.

use std::collections::HashMap;

/// The eye columns of MaleCNS, written by `uv run validate columns`.
const MALECNS_EYE_COLUMNS: &str = include_str!("../../annotations/eye-columns-malecns-v1.0.csv");

/// Each neuron's column, written by the same tool.
const MALECNS_OPTIC_COLUMNS: &str =
    include_str!("../../annotations/optic-columns-malecns-v1.0.csv");

/// Measured ommatidial viewing unit vectors for MaleCNS, written by `uv run validate eye-map`.
const MALECNS_EYE_DIRECTIONS: &str =
    include_str!("../../annotations/eye-directions-malecns-v1.0.csv");

/// On what ground a neuron is given its column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placed {
    /// The dataset's annotation table says so.
    Dataset,
    /// The dataset authors' spreadsheet of column assignments says so.
    Spreadsheet,
    /// Inferred by this project from where the neuron's contacts go. Only
    /// outer photoreceptors are placed this way.
    Contacts,
}

/// The column one neuron belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpticColumn {
    pub body: u64,
    /// `true` for the left side.
    pub left: bool,
    pub hex1: u8,
    pub hex2: u8,
    pub placed: Placed,
}

impl OpticColumn {
    /// The column's name within its side: `12_07`.
    pub fn name(&self) -> String {
        format!("{:02}_{:02}", self.hex1, self.hex2)
    }
}

/// The column of every neuron of a dataset that can be given one, ascending
/// by body. `None` for a dataset the crate has none for.
pub fn optic_columns(dataset: &str) -> Option<Vec<OpticColumn>> {
    (dataset == "malecns-v1.0").then(|| {
        MALECNS_OPTIC_COLUMNS
            .lines()
            .filter(|line| !line.starts_with('#') && !line.starts_with("body,") && !line.is_empty())
            .map(|line| {
                let cells: Vec<&str> = line.split(',').collect();
                assert_eq!(cells.len(), 5, "the table has five columns: {line}");
                OpticColumn {
                    body: cells[0].parse().expect("a body ID"),
                    left: cells[1] == "L",
                    hex1: cells[2].parse().expect("a hex coordinate"),
                    hex2: cells[3].parse().expect("a hex coordinate"),
                    placed: match cells[4] {
                        "dataset" => Placed::Dataset,
                        "spreadsheet" => Placed::Spreadsheet,
                        "contacts" => Placed::Contacts,
                        other => panic!("a neuron placed by {other}"),
                    },
                }
            })
            .collect()
    })
}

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

/// The measured viewing unit vector of one ommatidium in the head frame
/// (`+x` forward, `+y` left, `+z` up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EyeDirection {
    /// `true` for the left eye.
    pub left: bool,
    pub hex1: u8,
    pub hex2: u8,
    pub direction: [f64; 3],
}

/// The measured ommatidial viewing directions the crate carries for a dataset
/// (`Zhao 2025` female micro-CT optics mapped onto MaleCNS medulla hex
/// coordinates), right eye first and then left. `None` for a dataset it has
/// none for.
pub fn eye_directions(dataset: &str) -> Option<Vec<EyeDirection>> {
    (dataset == "malecns-v1.0").then(|| {
        MALECNS_EYE_DIRECTIONS
            .lines()
            .filter(|line| !line.starts_with('#') && !line.starts_with("side,") && !line.is_empty())
            .map(|line| {
                let cells: Vec<&str> = line.split(',').collect();
                assert_eq!(
                    cells.len(),
                    6,
                    "the direction table has six columns: {line}"
                );
                EyeDirection {
                    left: cells[0] == "L",
                    hex1: cells[1].parse().expect("a hex coordinate"),
                    hex2: cells[2].parse().expect("a hex coordinate"),
                    direction: [
                        cells[3].parse().expect("x component"),
                        cells[4].parse().expect("y component"),
                        cells[5].parse().expect("z component"),
                    ],
                }
            })
            .collect()
    })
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
    let mut added = vec![("eye_column", values)];
    if let Some(placed) = optic_columns(dataset) {
        // How many outer photoreceptors each column has: the neurons placed by
        // their contacts are those and no others.
        let mut outer: HashMap<(bool, u8, u8), u32> = HashMap::new();
        for neuron in placed
            .iter()
            .filter(|neuron| neuron.placed == Placed::Contacts)
        {
            *outer
                .entry((neuron.left, neuron.hex1, neuron.hex2))
                .or_default() += 1;
        }
        let mut names = vec![None; body_ids.len()];
        let mut counts = vec![None; body_ids.len()];
        for neuron in &placed {
            if let Ok(row) = body_ids.binary_search(&neuron.body) {
                names[row] = Some(neuron.name());
                let count = outer.get(&(neuron.left, neuron.hex1, neuron.hex2));
                counts[row] = Some(count.copied().unwrap_or(0).to_string());
            }
        }
        added.push(("optic_column", names));
        added.push(("outer_photoreceptors", counts));
    }
    added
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

    #[test]
    fn every_neuron_that_can_be_placed_has_its_column() {
        let placed = optic_columns("malecns-v1.0").unwrap();
        let by = |ground: Placed| placed.iter().filter(|n| n.placed == ground).count();
        assert_eq!(
            (
                by(Placed::Dataset),
                by(Placed::Spreadsheet),
                by(Placed::Contacts)
            ),
            (23_720, 2_631, 3_343)
        );
        assert!(placed.windows(2).all(|pair| pair[0].body < pair[1].body));
        assert!(optic_columns("test-v1").is_none());

        // Columns by the number of outer photoreceptors placed in them: 240 have
        // exactly six, and none has more than eleven.
        let mut outer: HashMap<(bool, u8, u8), u32> = HashMap::new();
        for neuron in placed.iter().filter(|n| n.placed == Placed::Contacts) {
            *outer
                .entry((neuron.left, neuron.hex1, neuron.hex2))
                .or_default() += 1;
        }
        assert_eq!(outer.values().filter(|&&count| count == 6).count(), 240);
        assert_eq!(outer.values().max(), Some(&11));

        // As columns of a neuron table.
        let photoreceptor = placed
            .iter()
            .find(|n| n.placed == Placed::Contacts)
            .unwrap();
        let ids = [1, photoreceptor.body, u64::MAX];
        let added = super::columns("malecns-v1.0", &ids);
        let names: Vec<&str> = added.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            names,
            ["eye_column", "optic_column", "outer_photoreceptors"]
        );
        // An outer photoreceptor has no eye column and has an optic column.
        assert!(added[0].1[1].is_none());
        assert_eq!(
            added[1].1[1].as_deref(),
            Some(photoreceptor.name().as_str())
        );
        assert!(added[2].1[1].as_deref().unwrap().parse::<u32>().unwrap() >= 1);
        assert!(added[1].1[0].is_none() && added[2].1[2].is_none());
    }

    #[test]
    fn the_malecns_eye_directions_are_unit_and_mirror_symmetric() {
        let cols = eye_columns("malecns-v1.0").unwrap();
        let dirs = eye_directions("malecns-v1.0").unwrap();
        assert_eq!(dirs.len(), cols.len());
        let mut by_key = HashMap::new();
        for (col, dir) in cols.iter().zip(&dirs) {
            assert_eq!(
                (col.left, col.hex1, col.hex2),
                (dir.left, dir.hex1, dir.hex2)
            );
            let [x, y, z] = dir.direction;
            let norm = (x * x + y * y + z * z).sqrt();
            assert!((norm - 1.0).abs() < 1e-6, "non-unit norm {norm}");
            by_key.insert((dir.left, dir.hex1, dir.hex2), dir.direction);
        }
        // Columns present on both sides are exact sagittal mirror images (y -> -y).
        let mut mirrored = 0;
        for dir in dirs.iter().filter(|d| !d.left) {
            if let Some(&left) = by_key.get(&(true, dir.hex1, dir.hex2)) {
                assert!((left[0] - dir.direction[0]).abs() < 1e-6);
                assert!((left[1] + dir.direction[1]).abs() < 1e-6);
                assert!((left[2] - dir.direction[2]).abs() < 1e-6);
                mirrored += 1;
            }
        }
        assert!(mirrored > 800);
        // Frontal binocular overlap exists on both eyes.
        assert!(dirs.iter().any(|d| !d.left && d.direction[1] > 0.0));
        assert!(dirs.iter().any(|d| d.left && d.direction[1] < 0.0));
        // Dorsal rim area sits in the upper hemisphere (mean elevation > 50 deg).
        let dra_el: Vec<f64> = cols
            .iter()
            .zip(&dirs)
            .filter(|(c, _)| c.kind == "DRA")
            .map(|(_, d)| d.direction[2].clamp(-1.0, 1.0).asin().to_degrees())
            .collect();
        assert_eq!(dra_el.len(), 82);
        assert!(dra_el.iter().sum::<f64>() / dra_el.len() as f64 > 50.0);
        assert!(eye_directions("test-v1").is_none());
    }
}
