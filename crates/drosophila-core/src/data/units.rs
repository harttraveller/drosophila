//! The unit table: the named groups of input and output neurons that a harness
//! connects body channels to. A unit is one cell type on one side.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use arrow_array::{Array, ArrayRef, RecordBatch, StringArray, UInt32Array};

use super::error::DataError;
use super::manifest::RoleAccount;
use super::table::{Selector, Table};

/// The role a MaleCNS superclass gives a neuron at the edge of the nervous system,
/// or `None` for neurons inside it. Classes still marked "to be confirmed" (`_tbc`)
/// count with the class they are expected to join.
pub fn role_of(superclass: &str) -> Option<&'static str> {
    match superclass {
        "cb_sensory"
        | "ol_sensory"
        | "vnc_sensory"
        | "sensory_ascending"
        | "sensory_descending"
        | "cb_sensory_tbc"
        | "vnc_sensory_tbc"
        | "sensory_ascending_tbc" => Some("sensory"),
        "cb_motor" | "vnc_motor" => Some("motor"),
        "descending_neuron" | "descending_neuron_tbc" => Some("descending"),
        "ascending_neuron" => Some("ascending"),
        _ => None,
    }
}

/// The side code for a neuron: the soma side, or the nerve root side for neurons
/// whose soma is outside the volume. `U` means the annotation gives neither.
pub fn side_of(soma_side: Option<&str>, root_side: Option<&str>) -> &'static str {
    match soma_side.or(root_side) {
        Some("L") => "L",
        Some("R") => "R",
        Some("M") => "M",
        _ => "U",
    }
}

/// Neuron columns summarised per unit: the distinct values among the unit's
/// neurons, sorted and joined with `|`, or missing if no neuron has a value.
pub const SUMMARISED: [&str; 10] = [
    "superclass",
    "class",
    "subclass",
    "entryNerve",
    "exitNerve",
    "flywireType",
    "mancType",
    "dimorphism",
    "fruDsx",
    "transmitter",
];

/// The columns every unit table has, before the summarised ones.
const FIXED: [&str; 6] = ["name", "role", "type", "side", "count", "selector"];

fn text(values: Vec<Option<String>>) -> ArrayRef {
    Arc::new(StringArray::from(values))
}

/// Builds the unit table from a neuron table.
///
/// Every neuron with a `role` and a `type` joins the unit `(role, type, side)`,
/// named `type@side`. A neuron table without a `role` column gives an empty table.
pub(crate) fn build(neurons: &Table) -> Result<(Table, Vec<RoleAccount>), DataError> {
    let mut members: BTreeMap<(String, String, String), Vec<u32>> = BTreeMap::new();
    let mut accounts: BTreeMap<String, RoleAccount> = BTreeMap::new();

    if neurons.has_column("role") {
        let role = neurons.strings("role")?;
        let kind = neurons.strings("type")?;
        let side = neurons.strings("side")?;
        for row in 0..neurons.len() {
            if !role.is_valid(row) {
                continue;
            }
            let account = accounts
                .entry(role.value(row).to_owned())
                .or_insert_with(|| RoleAccount {
                    role: role.value(row).to_owned(),
                    neurons: 0,
                    units: 0,
                    neurons_without_unit: 0,
                });
            account.neurons += 1;
            if kind.is_valid(row) {
                let key = (
                    role.value(row).to_owned(),
                    kind.value(row).to_owned(),
                    side.value(row).to_owned(),
                );
                members.entry(key).or_default().push(row as u32);
            } else {
                account.neurons_without_unit += 1;
            }
        }
    }

    let summarised: Vec<&str> = SUMMARISED
        .into_iter()
        .filter(|name| neurons.is_text(name))
        .collect();
    let mut names = Vec::with_capacity(members.len());
    let mut roles = Vec::with_capacity(members.len());
    let mut types = Vec::with_capacity(members.len());
    let mut sides = Vec::with_capacity(members.len());
    let mut counts = Vec::with_capacity(members.len());
    let mut selectors = Vec::with_capacity(members.len());
    let mut summaries: Vec<Vec<Option<String>>> = vec![Vec::new(); summarised.len()];
    let mut seen = BTreeSet::new();

    for ((role, kind, side), rows) in &members {
        let name = format!("{kind}@{side}");
        if !seen.insert(name.clone()) {
            return Err(DataError::Selector(format!(
                "unit name '{name}' is produced by more than one role"
            )));
        }
        let selector = Selector::new([
            ("role", vec![role.as_str()]),
            ("type", vec![kind.as_str()]),
            ("side", vec![side.as_str()]),
        ]);
        if let Some(account) = accounts.get_mut(role) {
            account.units += 1;
        }
        for (column, summary) in summarised.iter().zip(&mut summaries) {
            let values = neurons.strings(column)?;
            let distinct: BTreeSet<&str> = rows
                .iter()
                .map(|&row| row as usize)
                .filter(|&row| values.is_valid(row))
                .map(|row| values.value(row))
                .collect();
            summary.push(if distinct.is_empty() {
                None
            } else {
                Some(distinct.into_iter().collect::<Vec<_>>().join("|"))
            });
        }
        names.push(Some(name));
        roles.push(Some(role.clone()));
        types.push(Some(kind.clone()));
        sides.push(Some(side.clone()));
        counts.push(rows.len() as u32);
        selectors.push(Some(selector.to_json()));
    }

    let count: ArrayRef = Arc::new(UInt32Array::from(counts));
    let fixed = [
        text(names),
        text(roles),
        text(types),
        text(sides),
        count,
        text(selectors),
    ];
    let columns = FIXED.into_iter().zip(fixed).chain(
        summarised
            .iter()
            .copied()
            .zip(summaries.into_iter().map(text)),
    );
    let batch = RecordBatch::try_from_iter(columns).expect("unit columns have equal lengths");
    Ok((Table::new(batch), accounts.into_values().collect()))
}

/// Resolves every unit's selector against the neuron table and checks its count.
pub(crate) fn enforce(units: &Table, neurons: &Table) -> Result<(), DataError> {
    let names = units.strings("name")?;
    let selectors = units.strings("selector")?;
    let counts = units
        .batch()
        .column_by_name("count")
        .and_then(|column| column.as_any().downcast_ref::<UInt32Array>())
        .ok_or_else(|| {
            DataError::Selector("the unit table has no 32-bit 'count' column".to_owned())
        })?;
    for row in 0..units.len() {
        if !names.is_valid(row) || !selectors.is_valid(row) || !counts.is_valid(row) {
            return Err(DataError::Selector(format!(
                "unit {row} has a missing name, selector or count"
            )));
        }
        let selector = Selector::from_json(selectors.value(row))?;
        neurons
            .select_exactly(&selector, counts.value(row) as usize)
            .map_err(|error| {
                DataError::Selector(format!("unit '{}': {error}", names.value(row)))
            })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A neuron as (role, type, side, class).
    type Neuron<'a> = (Option<&'a str>, Option<&'a str>, &'a str, Option<&'a str>);

    fn neurons(rows: &[Neuron<'_>]) -> Table {
        let column =
            |pick: fn(&Neuron<'_>) -> Option<String>| text(rows.iter().map(pick).collect());
        Table::new(
            RecordBatch::try_from_iter([
                ("role", column(|row| row.0.map(str::to_owned))),
                ("type", column(|row| row.1.map(str::to_owned))),
                ("side", column(|row| Some(row.2.to_owned()))),
                ("class", column(|row| row.3.map(str::to_owned))),
            ])
            .unwrap(),
        )
    }

    fn column(table: &Table, name: &str) -> Vec<Option<String>> {
        table
            .strings(name)
            .unwrap()
            .iter()
            .map(|value| value.map(str::to_owned))
            .collect()
    }

    #[test]
    fn groups_typed_edge_neurons_by_role_type_and_side() {
        let table = neurons(&[
            (Some("sensory"), Some("LB3c"), "L", Some("gustatory")),
            (None, Some("LC4"), "L", None),
            (Some("sensory"), Some("LB3c"), "R", Some("gustatory")),
            (Some("sensory"), None, "L", Some("gustatory")),
            (Some("sensory"), Some("LB3c"), "L", Some("chemosensory")),
            (Some("motor"), Some("MN9"), "U", None),
        ]);
        let (units, roles) = build(&table).unwrap();

        assert_eq!(
            units.column_names(),
            ["name", "role", "type", "side", "count", "selector", "class"]
        );
        assert_eq!(
            column(&units, "name"),
            [Some("MN9@U"), Some("LB3c@L"), Some("LB3c@R")].map(|n| n.map(str::to_owned))
        );
        assert_eq!(
            column(&units, "class"),
            [None, Some("chemosensory|gustatory"), Some("gustatory")].map(|n| n.map(str::to_owned))
        );
        assert_eq!(
            column(&units, "selector")[1].as_deref(),
            Some(r#"{"role":["sensory"],"side":["L"],"type":["LB3c"]}"#)
        );
        let counts = units.batch().column_by_name("count").unwrap();
        let counts = counts.as_any().downcast_ref::<UInt32Array>().unwrap();
        assert_eq!(counts.values(), &[1, 2, 1]);

        assert_eq!(
            roles,
            [
                RoleAccount {
                    role: "motor".to_owned(),
                    neurons: 1,
                    units: 1,
                    neurons_without_unit: 0
                },
                RoleAccount {
                    role: "sensory".to_owned(),
                    neurons: 4,
                    units: 2,
                    neurons_without_unit: 1
                },
            ]
        );
        enforce(&units, &table).unwrap();
    }

    #[test]
    fn enforcement_catches_a_unit_that_no_longer_matches() {
        let built_from = neurons(&[(Some("motor"), Some("MN9"), "L", None)]);
        let (units, _) = build(&built_from).unwrap();
        let drifted = neurons(&[
            (Some("motor"), Some("MN9"), "L", None),
            (Some("motor"), Some("MN9"), "L", None),
        ]);
        let error = enforce(&units, &drifted).unwrap_err().to_string();
        assert!(
            error.contains("unit 'MN9@L'") && error.contains("expected 1"),
            "{error}"
        );
    }

    #[test]
    fn refuses_one_name_for_two_roles() {
        let table = neurons(&[
            (Some("motor"), Some("X"), "L", None),
            (Some("sensory"), Some("X"), "L", None),
        ]);
        assert!(build(&table).is_err());
    }

    #[test]
    fn a_table_without_roles_has_no_units() {
        let side: ArrayRef = text(vec![Some("L".to_owned())]);
        let table = Table::new(RecordBatch::try_from_iter([("side", side)]).unwrap());
        let (units, roles) = build(&table).unwrap();
        assert!(units.is_empty() && roles.is_empty());
        assert_eq!(units.column_names(), FIXED);
        enforce(&units, &table).unwrap();
    }

    #[test]
    fn roles_and_sides_follow_the_annotation_vocabulary() {
        assert_eq!(role_of("vnc_sensory"), Some("sensory"));
        assert_eq!(role_of("sensory_ascending_tbc"), Some("sensory"));
        assert_eq!(role_of("cb_motor"), Some("motor"));
        assert_eq!(role_of("descending_neuron"), Some("descending"));
        assert_eq!(role_of("ascending_neuron"), Some("ascending"));
        assert_eq!(role_of("ol_intrinsic"), None);
        assert_eq!(role_of("efferent_ascending"), None);

        assert_eq!(side_of(Some("L"), Some("R")), "L");
        assert_eq!(side_of(None, Some("R")), "R");
        assert_eq!(side_of(Some("M"), None), "M");
        assert_eq!(side_of(None, Some("unknown")), "U");
        assert_eq!(side_of(None, None), "U");
    }
}
