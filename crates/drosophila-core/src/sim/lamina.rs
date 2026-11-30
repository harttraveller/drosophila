//! The columns of the lamina as a dataset holds them, and what stands in for
//! the outer photoreceptors it lacks.
//!
//! A column of the fly's lamina has six outer photoreceptors, R1 to R6, that
//! look at one point, and the cells they release onto. MaleCNS holds a third of
//! those photoreceptors: most of its columns have fewer than six and many have
//! none (`vault/design/outer photoreceptors.md`). [`Lamina`] reads from a graph
//! file which photoreceptors and which lamina cells each column has, through
//! the neuron table's `optic_column`.
//!
//! **The stand-in** ([`Lamina::install`]) gives a fly one sender for each
//! column with fewer than six outer photoreceptors
//! ([`crate::kernel::Fly::add_sender`]). The sender stands for the missing ones
//! together: it is a graded cell that follows the light put on its column and
//! releases onto the column's L1, L2, L3 and T1 through the contacts six
//! photoreceptors make in the columns that have exactly six, times the share
//! that is missing. It is a stand-in in the project's sense: it decides
//! nothing, it is the same for every fly, it is listed in
//! `vault/record/deviations.md`, and a fly has it only if a run asks for it.
//!
//! **Light** ([`Lamina::light`]) is a current held on a column's
//! photoreceptors and on its sender. How much light is how much current is not
//! decided here: the current is given.

use std::collections::BTreeMap;

use arrow_array::Array;
use serde::{Deserialize, Serialize};

use super::{Fly, SimError};
use crate::data::{GraphFile, Table};
use crate::harness::channels::ommatidium;
use crate::harness::{Condition, InputKind, Layout};
use crate::kernel::{self, FieldCompartment, Graph, Real};

/// The cell types of a column the outer photoreceptors release onto and the
/// dataset places in columns. The amacrine cells and L4 are reached too and
/// are placed in none, so the stand-in gives them nothing.
pub const RECEIVERS: [&str; 4] = ["L1", "L2", "L3", "T1"];

/// The outer photoreceptors of a whole column of the fly.
pub const WHOLE: u32 = 6;

/// The name of the stand-in for missing outer photoreceptors, as a variant lists it.
pub const OUTER_PHOTORECEPTORS: &str = "outer photoreceptors";

/// The name of the blowfly lamina cartridge extracellular field potential stand-in
/// (`Weckstrom 2010`, *Calliphora vicina*; hypothesis H5 of Q032), as a variant lists it.
pub const CARTRIDGE_POTENTIAL: &str = "cartridge potential";

/// The name of the graded photoreceptor phototransduction stand-in
/// (`vault/design/eye geometry and phototransduction.md`, Q023 steps 5–6),
/// converting each column's `ommatidium` world luminance into a depolarising
/// receptor current on every photoreceptor (`R1-R6`, `R7`, `R8`) and stand-in
/// sender of that column.
pub const PHOTOTRANSDUCTION: &str = "phototransduction";

/// Asymptotic depolarisation of the compressive phototransduction curve in mV
/// above dark rest (`Dau 2016#^c07`, `Juusola 2001#^c05`: 22–40 mV steady bright
/// plateau).
pub const PHOTOTRANSDUCTION_VMAX_MV: f64 = 30.0;

/// Half-saturation world radiance (`L in [0, 1]`) of the compressive
/// phototransduction curve `V_max * L / (L + L_half)`.
pub const PHOTOTRANSDUCTION_HALF: f64 = 0.25;

/// First-order time constant of the blowfly lamina cartridge field potential
/// to dim steps (`Weckstrom 2010#^c24`, *Calliphora*, not *Drosophila*), in ms.
pub const BLOWFLY_FP_TAU_MS: f64 = 30.0;

/// Hexagonal-grid radius of the spatial pool for the blowfly cartridge field
/// potential: radius 4 (diameter 9 columns ≈ 45° at 5° spacing,
/// `Weckstrom 2010#^c32`, *Calliphora*, not *Drosophila*).
pub const BLOWFLY_FP_HEX_RADIUS: i32 = 4;

/// One column of the lamina on one side.
#[derive(Debug, Clone, PartialEq)]
pub struct Cartridge {
    pub left: bool,
    /// The column's name within its side: `12_07`.
    pub column: String,
    /// Every photoreceptor the dataset has for it, outer and inner, as rows of
    /// the neuron table.
    pub photoreceptors: Vec<u32>,
    /// The outer photoreceptors (`R1-R6`) the dataset has for it, as rows of
    /// the neuron table.
    pub outer_photoreceptors: Vec<u32>,
    /// How many of them are outer photoreceptors.
    pub outer: u32,
    /// Its cells of each of [`RECEIVERS`].
    pub cells: [Vec<u32>; 4],
}

/// Light on some columns, as a variant writes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Light {
    /// The sides lit, `L` or `R`. Both if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Vec<String>>,
    /// The columns lit, by name. All if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<String>>,
    /// The current held on each photoreceptor of a lit column, and on its
    /// sender, in the millivolts it would settle at.
    pub current: f64,
    /// Seconds from the start when light turns on. Whole run if both `from`
    /// and `until` are absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<f64>,
    /// Seconds from the start when light turns off. Until the end if absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<f64>,
}

impl Light {
    /// Whether this light is timed rather than held for the whole run.
    pub fn is_timed(&self) -> bool {
        self.from.is_some() || self.until.is_some()
    }
}

/// Parses a column name like `"12_07"` into its two hex coordinates `(12, 7)`.
fn parse_hex(column: &str) -> Option<(i32, i32)> {
    let (h1, h2) = column.split_once('_')?;
    Some((h1.parse().ok()?, h2.parse().ok()?))
}

/// Hexagonal distance on MaleCNS `(hex1, hex2)` coordinates.
fn hex_distance(a: (i32, i32), b: (i32, i32)) -> i32 {
    let dh1 = a.0 - b.0;
    let dh2 = a.1 - b.1;
    dh1.abs().max(dh2.abs()).max((dh1 - dh2).abs())
}

/// The columns of the lamina of one graph file under one graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Lamina {
    /// Right side first, then left; within a side by name.
    pub cartridges: Vec<Cartridge>,
    /// The signed contacts six outer photoreceptors make onto their column's
    /// cells of each of [`RECEIVERS`]: the median over the columns that have
    /// exactly six. Zero where no such column has a cell of the type.
    pub whole: [i32; 4],
}

fn wrong(message: String) -> SimError {
    SimError::World(message)
}

/// Half away from zero.
fn nearest(numerator: i64, denominator: i64) -> i64 {
    let half = denominator / 2;
    if numerator >= 0 {
        (numerator + half) / denominator
    } else {
        -((-numerator + half) / denominator)
    }
}

impl Lamina {
    /// Reads the columns from a file's neuron table, and the contacts of the
    /// whole ones from `graph`, which is the file's graph as the run's model
    /// signs it. Fails for a file whose neurons have no `optic_column`.
    pub fn of(file: &GraphFile, graph: &Graph) -> Result<Self, SimError> {
        Self::from_table(file.neurons(), graph)
    }

    /// The same from a neuron table: its `type`, `side`, `superclass` and
    /// `optic_column`.
    pub fn from_table(table: &Table, graph: &Graph) -> Result<Self, SimError> {
        let text = |name: &str| {
            table
                .strings(name)
                .map_err(|error| wrong(format!("the columns of the lamina: {error}")))
        };
        let (kinds, sides) = (text("type")?, text("side")?);
        let (columns, classes) = (text("optic_column")?, text("superclass")?);
        let mut found: BTreeMap<(bool, String), Cartridge> = BTreeMap::new();
        for row in 0..table.len() {
            if columns.is_null(row) || sides.is_null(row) {
                continue;
            }
            let key = (sides.value(row) == "L", columns.value(row).to_owned());
            let cartridge = found.entry(key.clone()).or_insert_with(|| Cartridge {
                left: key.0,
                column: key.1.clone(),
                photoreceptors: Vec::new(),
                outer_photoreceptors: Vec::new(),
                outer: 0,
                cells: Default::default(),
            });
            let kind = if kinds.is_null(row) {
                ""
            } else {
                kinds.value(row)
            };
            if !classes.is_null(row) && classes.value(row) == "ol_sensory" {
                cartridge.photoreceptors.push(row as u32);
                if kind == "R1-R6" {
                    cartridge.outer_photoreceptors.push(row as u32);
                    cartridge.outer += 1;
                }
            } else if let Some(which) = RECEIVERS.iter().position(|&name| name == kind) {
                cartridge.cells[which].push(row as u32);
            }
        }

        // What the six of a whole column put on each kind of cell of it.
        let mut sums: [Vec<i64>; 4] = Default::default();
        for cartridge in found.values().filter(|cartridge| cartridge.outer == WHOLE) {
            for (which, cells) in cartridge.cells.iter().enumerate() {
                if cells.is_empty() {
                    continue;
                }
                let mut sum = 0i64;
                for &row in &cartridge.photoreceptors {
                    if kinds.is_null(row as usize) || kinds.value(row as usize) != "R1-R6" {
                        continue;
                    }
                    let (targets, counts) = graph.out_edges(row);
                    for (target, &contacts) in targets.iter().zip(counts) {
                        if cells.contains(target) {
                            sum += i64::from(contacts);
                        }
                    }
                }
                sums[which].push(sum);
            }
        }
        let whole = sums.map(|mut sums| {
            sums.sort_unstable();
            match sums.len() {
                0 => 0,
                count if count % 2 == 1 => sums[count / 2] as i32,
                count => nearest(sums[count / 2 - 1] + sums[count / 2], 2) as i32,
            }
        });

        // Right side first, as the eye's tables have it.
        let mut cartridges: Vec<Cartridge> = found.into_values().collect();
        cartridges.sort_by(|a, b| (a.left, &a.column).cmp(&(b.left, &b.column)));
        Ok(Self { cartridges, whole })
    }

    /// The contacts of the sender that stands in for a column's missing outer
    /// photoreceptors, as targets with signed contacts. Empty for a column with
    /// six or more.
    pub fn stand_in(&self, cartridge: &Cartridge) -> Vec<(u32, i32)> {
        let missing = i64::from(WHOLE.saturating_sub(cartridge.outer));
        let mut edges = Vec::new();
        if missing == 0 {
            return edges;
        }
        for (cells, &whole) in cartridge.cells.iter().zip(&self.whole) {
            if cells.is_empty() {
                continue;
            }
            let all = nearest(i64::from(whole) * missing, i64::from(WHOLE));
            // Among a column's cells of one kind (nearly always one) equally,
            // what is left over to the first.
            let each = all / cells.len() as i64;
            for (index, &cell) in cells.iter().enumerate() {
                let contacts = if index == 0 {
                    all - each * (cells.len() as i64 - 1)
                } else {
                    each
                };
                if contacts != 0 {
                    edges.push((cell, contacts as i32));
                }
            }
        }
        edges
    }

    /// Gives a fly's brain the senders that stand in for the missing outer
    /// photoreceptors, unless it has them already, and takes any current off
    /// them. Returns each column's sender, in the order of
    /// [`Lamina::cartridges`]; `None` for a column that needs none.
    pub fn install<R: Real>(
        &self,
        brain: &mut kernel::Fly<R>,
    ) -> Result<Vec<Option<u32>>, SimError> {
        let wanted: Vec<Vec<(u32, i32)>> = self
            .cartridges
            .iter()
            .map(|cartridge| self.stand_in(cartridge))
            .collect();
        let count = wanted.iter().filter(|edges| !edges.is_empty()).count();
        if brain.senders() == 0 {
            for edges in wanted.iter().filter(|edges| !edges.is_empty()) {
                brain.add_sender(edges)?;
            }
        } else if brain.senders() != count {
            return Err(wrong(format!(
                "the fly has {} senders and the stand-in for the outer photoreceptors is {count}",
                brain.senders()
            )));
        }
        let mut next = 0u32;
        let mut senders = Vec::with_capacity(wanted.len());
        for edges in &wanted {
            senders.push((!edges.is_empty()).then(|| {
                next += 1;
                next - 1
            }));
        }
        for sender in 0..next {
            brain.set_sender_current(sender, 0.0)?;
        }
        Ok(senders)
    }

    /// Returns the cartridge sender mapping (matching [`Lamina::install`]) when
    /// senders are already installed on `brain`, without modifying `brain`.
    pub fn installed_senders<R: Real>(
        &self,
        brain: &kernel::Fly<R>,
    ) -> Result<Option<Vec<Option<u32>>>, SimError> {
        if brain.senders() == 0 {
            return Ok(None);
        }
        let wanted: Vec<bool> = self
            .cartridges
            .iter()
            .map(|cartridge| !self.stand_in(cartridge).is_empty())
            .collect();
        let count = wanted.iter().filter(|&&needed| needed).count();
        if brain.senders() != count {
            return Err(wrong(format!(
                "the fly has {} senders and the stand-in for the outer photoreceptors is {count}",
                brain.senders()
            )));
        }
        let mut next = 0u32;
        let senders = wanted
            .into_iter()
            .map(|needed| {
                needed.then(|| {
                    next += 1;
                    next - 1
                })
            })
            .collect();
        Ok(Some(senders))
    }

    /// Installs the blowfly lamina cartridge extracellular field potential
    /// (`Weckstrom 2010`, *Calliphora vicina*; hypothesis H5 of Q032): each
    /// cartridge pools the outer photoreceptors (`R1-R6` and, where present,
    /// its stand-in sender) over all cartridges on the same eye within
    /// [`BLOWFLY_FP_HEX_RADIUS`] hex steps (~45° diameter) with time constant
    /// [`BLOWFLY_FP_TAU_MS`] (30 ms), and subtracts that potential from its
    /// outer photoreceptors' voltages before computing release.
    pub fn install_cartridge_potential<R: Real>(
        &self,
        brain: &mut kernel::Fly<R>,
        senders: Option<&[Option<u32>]>,
    ) -> Result<(), SimError> {
        let neurons = brain.neuron_count() as u32;
        let mut coords: Vec<Option<(i32, i32)>> = Vec::with_capacity(self.cartridges.len());
        let mut sources_list: Vec<Vec<(u32, u32)>> = Vec::with_capacity(self.cartridges.len());
        let mut members_list: Vec<Vec<u32>> = Vec::with_capacity(self.cartridges.len());
        for (index, cartridge) in self.cartridges.iter().enumerate() {
            coords.push(parse_hex(&cartridge.column));
            let mut sources: Vec<(u32, u32)> = cartridge
                .outer_photoreceptors
                .iter()
                .map(|&row| (row, 1))
                .collect();
            let mut members: Vec<u32> = cartridge.outer_photoreceptors.clone();
            if let Some(sender) = senders.and_then(|s| s[index]) {
                let missing = WHOLE.saturating_sub(cartridge.outer).max(1);
                let id = neurons + sender;
                sources.push((id, missing));
                members.push(id);
            }
            sources_list.push(sources);
            members_list.push(members);
        }
        let mut compartments = Vec::with_capacity(self.cartridges.len());
        for (index, cartridge) in self.cartridges.iter().enumerate() {
            let mut neighbours = Vec::new();
            if let Some(here) = coords[index] {
                for (other_idx, other) in self.cartridges.iter().enumerate() {
                    if other.left != cartridge.left || sources_list[other_idx].is_empty() {
                        continue;
                    }
                    if let Some(there) = coords[other_idx]
                        && hex_distance(here, there) <= BLOWFLY_FP_HEX_RADIUS
                    {
                        neighbours.push(other_idx as u32);
                    }
                }
            } else if !sources_list[index].is_empty() {
                neighbours.push(index as u32);
            }
            compartments.push(FieldCompartment {
                sources: sources_list[index].clone(),
                neighbours,
                members: members_list[index].clone(),
            });
        }
        brain.set_field_pools(BLOWFLY_FP_TAU_MS, &compartments)?;
        Ok(())
    }

    /// Validates `light` and returns the photoreceptor neuron rows and stand-in
    /// sender indices it selects.
    pub fn light_targets(
        &self,
        light: &Light,
        senders: Option<&[Option<u32>]>,
    ) -> Result<(Vec<u32>, Vec<u32>), SimError> {
        if !light.current.is_finite() {
            return Err(wrong(format!("light of {} mV", light.current)));
        }
        if let Some(from) = light.from
            && (!from.is_finite() || from < 0.0)
        {
            return Err(wrong(format!("light from {from} s is invalid")));
        }
        if let Some(until) = light.until
            && (!until.is_finite() || until < 0.0)
        {
            return Err(wrong(format!("light until {until} s is invalid")));
        }
        if let (Some(from), Some(until)) = (light.from, light.until)
            && until <= from
        {
            return Err(wrong(format!(
                "light from {from} s until {until} s is empty"
            )));
        }
        if let Some(side) = light
            .side
            .iter()
            .flatten()
            .find(|side| !["L", "R"].contains(&side.as_str()))
        {
            return Err(wrong(format!("light on side {side}: a side is L or R")));
        }
        let lit = |cartridge: &Cartridge| {
            let side = if cartridge.left { "L" } else { "R" };
            light
                .side
                .as_ref()
                .is_none_or(|sides| sides.iter().any(|name| name == side))
                && light
                    .columns
                    .as_ref()
                    .is_none_or(|columns| columns.contains(&cartridge.column))
        };
        if let Some(missing) = light.columns.iter().flatten().find(|name| {
            !self
                .cartridges
                .iter()
                .any(|cartridge| lit(cartridge) && &&cartridge.column == name)
        }) {
            return Err(wrong(format!(
                "light on column {missing}: there is no such column"
            )));
        }
        let mut rows = Vec::new();
        let mut chosen_senders = Vec::new();
        for (index, cartridge) in self.cartridges.iter().enumerate() {
            if !lit(cartridge) {
                continue;
            }
            rows.extend_from_slice(&cartridge.photoreceptors);
            if let Some(sender) = senders.and_then(|senders| senders[index]) {
                chosen_senders.push(sender);
            }
        }
        Ok((rows, chosen_senders))
    }

    /// Puts light on the columns it names: its current on every photoreceptor
    /// of each, and on the column's sender where `senders` (from
    /// [`Lamina::install`]) has one. A side or a column it names that the
    /// dataset does not have is refused.
    pub fn light<R: Real>(
        &self,
        fly: &mut Fly<R>,
        light: &Light,
        senders: Option<&[Option<u32>]>,
    ) -> Result<(), SimError> {
        let (rows, chosen_senders) = self.light_targets(light, senders)?;
        let suppressed = matches!(
            fly.condition(),
            crate::harness::Condition::BlankInput | crate::harness::Condition::NoInput
        );
        for sender in chosen_senders {
            let current = if suppressed { 0.0 } else { light.current };
            fly.brain_mut().set_sender_current(sender, current)?;
        }
        if !rows.is_empty() {
            fly.drive(InputKind::Current, &rows, light.current)?;
        }
        Ok(())
    }

    /// Builds the graded phototransduction stand-in linking each ommatidium's
    /// sensor slot in `layout` to its cartridge's photoreceptors (`R1-R6`, `R7`,
    /// `R8`) and, where installed, its `"outer photoreceptors"` stand-in sender.
    pub fn phototransduction(
        &self,
        layout: &Layout,
        senders: Option<&[Option<u32>]>,
    ) -> Phototransduction {
        let (_, channel) = layout
            .channel("ommatidium")
            .expect("the channel list has ommatidium");
        let start = layout
            .slot("ommatidium", channel.elements.first().expect("non-empty"))
            .expect("ommatidium start slot");
        let end = start + channel.elements.len();
        let mut columns = Vec::with_capacity(self.cartridges.len());
        for (index, cartridge) in self.cartridges.iter().enumerate() {
            let sender = senders.and_then(|s| s[index]);
            if cartridge.photoreceptors.is_empty() && sender.is_none() {
                continue;
            }
            let Some((h1, h2)) = parse_hex(&cartridge.column) else {
                continue;
            };
            let (Ok(h1), Ok(h2)) = (u8::try_from(h1), u8::try_from(h2)) else {
                continue;
            };
            let side = if cartridge.left { "left" } else { "right" };
            let element = format!("{side}.{}", ommatidium(h1, h2));
            let Some(slot) = layout.slot("ommatidium", &element) else {
                continue;
            };
            let mirror_slot = layout.mirrored_slot("ommatidium", &element).unwrap_or(slot);
            columns.push(PhototransductionColumn {
                slot,
                mirror_slot,
                neurons: cartridge.photoreceptors.clone(),
                sender,
                last: 0.0,
            });
        }
        Phototransduction {
            ommatidium_start: start,
            ommatidium_end: end,
            v_max: PHOTOTRANSDUCTION_VMAX_MV,
            half: PHOTOTRANSDUCTION_HALF,
            columns,
            frozen: None,
        }
    }
}

/// One column driven by [`Phototransduction`].
#[derive(Debug, Clone)]
struct PhototransductionColumn {
    slot: usize,
    mirror_slot: usize,
    neurons: Vec<u32>,
    sender: Option<u32>,
    last: f64,
}

/// Graded phototransduction stand-in (`vault/design/eye geometry and phototransduction.md`):
/// maps each ommatidium's luminance `L in [0, 1]` from the `ommatidium` sensor
/// channel to a compressive depolarising receptor current `v_max * L / (L + half)`
/// (in mV above dark rest) on that column's photoreceptors and stand-in sender.
#[derive(Debug, Clone)]
pub struct Phototransduction {
    ommatidium_start: usize,
    ommatidium_end: usize,
    v_max: f64,
    half: f64,
    columns: Vec<PhototransductionColumn>,
    frozen: Option<Vec<f64>>,
}

impl Phototransduction {
    /// Receptor current in millivolts above dark rest for world luminance `light`.
    pub fn current(&self, light: f64) -> f64 {
        let l = light.clamp(0.0, 1.0);
        if l <= 0.0 {
            0.0
        } else {
            self.v_max * l / (l + self.half)
        }
    }

    /// Slot range `[start, end)` of the `ommatidium` sensor channel consumed by
    /// this stand-in.
    pub(crate) fn ommatidium_range(&self) -> (usize, usize) {
        (self.ommatidium_start, self.ommatidium_end)
    }

    /// Number of columns driven.
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// Applies one tick's `ommatidium` sensor values to `brain`, respecting
    /// `condition` identically to [`crate::harness::Rig`].
    pub(crate) fn apply<R: Real>(
        &mut self,
        brain: &mut kernel::Fly<R>,
        sensors: &[f64],
        condition: Condition,
    ) -> Result<(), SimError> {
        let suppress = matches!(condition, Condition::BlankInput | Condition::NoInput);
        if condition == Condition::FrozenInput && self.frozen.is_none() {
            self.frozen = Some(sensors[self.ommatidium_start..self.ommatidium_end].to_vec());
        }
        let crossed = condition == Condition::SidesCrossed;
        let v_max = self.v_max;
        let half = self.half;
        let start = self.ommatidium_start;
        for column in &mut self.columns {
            let current = if suppress {
                0.0
            } else {
                let slot = if crossed {
                    column.mirror_slot
                } else {
                    column.slot
                };
                let light = match &self.frozen {
                    Some(frozen) => frozen[slot - start],
                    None => sensors[slot],
                };
                let l = light.clamp(0.0, 1.0);
                if l <= 0.0 {
                    0.0
                } else {
                    v_max * l / (l + half)
                }
            };
            if (current - column.last).abs() > 0.0 {
                for &neuron in &column.neurons {
                    brain.set_current(neuron, current)?;
                }
                if let Some(sender) = column.sender {
                    brain.set_sender_current(sender, current)?;
                }
                column.last = current;
            }
        }
        Ok(())
    }

    /// Clears cached currents and frozen input after a reset, zeroing the
    /// currents this stand-in drove on `brain`.
    pub(crate) fn reset<R: Real>(&mut self, brain: &mut kernel::Fly<R>) -> Result<(), SimError> {
        self.frozen = None;
        for column in &mut self.columns {
            if column.last != 0.0 {
                for &neuron in &column.neurons {
                    brain.set_current(neuron, 0.0)?;
                }
                if let Some(sender) = column.sender {
                    brain.set_sender_current(sender, 0.0)?;
                }
                column.last = 0.0;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_of_contacts_is_rounded_to_the_nearest() {
        assert_eq!(nearest(212 * 2, 6), 71);
        assert_eq!(nearest(-212 * 2, 6), -71);
        assert_eq!(nearest(-221 * 6, 6), -221);
        assert_eq!(nearest(3, 2), 2);
        assert_eq!(nearest(-3, 2), -2);
        assert_eq!(nearest(0, 6), 0);
    }

    /// A lamina of three columns on the right: `01_01` with six outer
    /// photoreceptors (rows 0 to 5) and an R7 (row 6), `01_02` with two (rows 7
    /// and 8), `01_03` with none. Each column has an L1, an L2 and a T1, and the
    /// first two an L3. Every photoreceptor makes 30, 31, 6 and 1 inhibitory
    /// contacts onto its column's four cells, but for one of the six, which makes
    /// 40 onto L1.
    fn small() -> (Table, Graph) {
        use std::sync::Arc;

        use arrow_array::{RecordBatch, StringArray};
        use arrow_schema::{DataType, Field, Schema};

        type Row = (&'static str, &'static str, Option<&'static str>);
        let mut rows: Vec<Row> = Vec::new();
        rows.extend([("R1-R6", "ol_sensory", Some("01_01")); 6]);
        rows.push(("R7y", "ol_sensory", Some("01_01")));
        rows.extend([("R1-R6", "ol_sensory", Some("01_02")); 2]);
        for (column, kinds) in [
            ("01_01", &["L1", "L2", "L3", "T1"][..]),
            ("01_02", &["L1", "L2", "L3", "T1"]),
            ("01_03", &["L1", "L2", "T1"]),
        ] {
            rows.extend(
                kinds
                    .iter()
                    .map(|&kind| (kind, "ol_intrinsic", Some(column))),
            );
        }
        // A neuron with no column, and a cell of another kind in a column.
        rows.push(("DNa02", "descending", None));
        rows.push(("Mi1", "ol_intrinsic", Some("01_01")));
        let column = |pick: fn(&Row) -> Option<String>| {
            Arc::new(StringArray::from(rows.iter().map(pick).collect::<Vec<_>>())) as _
        };
        let fields = ["type", "superclass", "optic_column", "side"]
            .map(|name| Field::new(name, DataType::Utf8, true));
        let batch = RecordBatch::try_new(
            Arc::new(Schema::new(fields.to_vec())),
            vec![
                column(|row| Some(row.0.to_owned())),
                column(|row| Some(row.1.to_owned())),
                column(|row| row.2.map(str::to_owned)),
                column(|_| Some("R".to_owned())),
            ],
        )
        .unwrap();

        let mut edges: Vec<(u32, u32, i16)> = Vec::new();
        for (photoreceptors, first_cell) in [(0u32..6, 9u32), (7..9, 13)] {
            for photoreceptor in photoreceptors {
                for (cell, contacts) in (first_cell..).zip([30i16, 31, 6, 1]) {
                    let more = if photoreceptor == 0 && cell == 9 {
                        10
                    } else {
                        0
                    };
                    edges.push((photoreceptor, cell, -(contacts + more)));
                }
            }
        }
        // The R7 reaches the L1 too, and is not counted among the six.
        edges.push((6, 9, -5));
        edges.sort_unstable();
        let mut row_ptr = vec![0u32; rows.len() + 1];
        for &(source, _, _) in &edges {
            row_ptr[source as usize + 1] += 1;
        }
        for neuron in 0..rows.len() {
            row_ptr[neuron + 1] += row_ptr[neuron];
        }
        let targets = edges.iter().map(|edge| edge.1).collect();
        let counts = edges.iter().map(|edge| edge.2).collect();
        let graph = Graph::from_parts(row_ptr, targets, counts).unwrap();
        (Table::new(batch), graph)
    }

    #[test]
    fn the_columns_are_read_from_the_table_and_the_whole_ones_set_the_contacts() {
        let (table, graph) = small();
        let lamina = Lamina::from_table(&table, &graph).unwrap();
        let names: Vec<(&str, u32, usize)> = lamina
            .cartridges
            .iter()
            .map(|c| (c.column.as_str(), c.outer, c.photoreceptors.len()))
            .collect();
        assert_eq!(names, [("01_01", 6, 7), ("01_02", 2, 2), ("01_03", 0, 0)]);
        assert_eq!(
            lamina.cartridges[0].cells,
            [vec![9], vec![10], vec![11], vec![12]]
        );
        assert!(lamina.cartridges[2].cells[2].is_empty());
        // One whole column: what its six make, the R7's five left out.
        assert_eq!(lamina.whole, [-190, -186, -36, -6]);
        assert!(lamina.stand_in(&lamina.cartridges[0]).is_empty());
        // Two of six: two thirds of the whole. None: all of it, and no L3 there.
        assert_eq!(
            lamina.stand_in(&lamina.cartridges[1]),
            [(13, -127), (14, -124), (15, -24), (16, -4)]
        );
        assert_eq!(
            lamina.stand_in(&lamina.cartridges[2]),
            [(17, -190), (18, -186), (19, -6)]
        );

        // On a fly: a sender for each of the two columns that lack some.
        let network = kernel::Network::new(std::sync::Arc::new(graph), kernel::Model::shiu());
        let mut fly = kernel::Fly::<f64>::new(network.unwrap(), kernel::Kernel::Dense, 0);
        let senders = lamina.install(&mut fly).unwrap();
        assert_eq!(senders, [None, Some(0), Some(1)]);
        assert_eq!(fly.senders(), 2);
        assert_eq!(
            fly.sender_targets(1).unwrap(),
            &[(17, -190), (18, -186), (19, -6)]
        );
        // Asked again, it adds none, and takes off any current.
        fly.set_sender_current(1, 20.0).unwrap();
        assert_eq!(lamina.install(&mut fly).unwrap(), senders);
        assert_eq!((fly.senders(), fly.sender_current(1).unwrap()), (2, 0.0));
        // A table with no column for its neurons has no lamina to read.
        let (table, graph) = small();
        let bare = Table::new(table.batch().project(&[0, 1, 3]).unwrap());
        assert!(Lamina::from_table(&bare, &graph).is_err());
    }

    #[test]
    fn a_column_is_stood_in_for_by_the_share_it_lacks() {
        let cartridge = |outer: u32, cells: [Vec<u32>; 4]| Cartridge {
            left: false,
            column: "01_01".to_owned(),
            photoreceptors: Vec::new(),
            outer_photoreceptors: Vec::new(),
            outer,
            cells,
        };
        let lamina = Lamina {
            cartridges: Vec::new(),
            whole: [-212, -221, -38, -6],
        };
        let one = |row: u32| vec![row];
        // None of six: the whole of it. No L3 in the column: nothing for it.
        let none = cartridge(0, [one(1), one(2), Vec::new(), one(4)]);
        assert_eq!(lamina.stand_in(&none), [(1, -212), (2, -221), (4, -6)]);
        // Four of six: a third. Two L2 cells share theirs, the odd one to the first.
        let four = cartridge(4, [one(1), vec![2, 3], one(5), one(4)]);
        assert_eq!(
            lamina.stand_in(&four),
            [(1, -71), (2, -37), (3, -37), (5, -13), (4, -2)]
        );
        // Six, or the eleven some columns have: nothing.
        assert!(
            lamina
                .stand_in(&cartridge(6, [one(1), one(2), one(3), one(4)]))
                .is_empty()
        );
        assert!(
            lamina
                .stand_in(&cartridge(11, [one(1), one(2), one(3), one(4)]))
                .is_empty()
        );
    }

    #[test]
    fn phototransduction_drives_photoreceptors_and_senders_under_conditions() {
        let (table, graph) = small();
        let lamina = Lamina::from_table(&table, &graph).unwrap();
        let network = kernel::Network::new(std::sync::Arc::new(graph), kernel::Model::shiu());
        let mut brain = kernel::Fly::<f64>::new(network.unwrap(), kernel::Kernel::Dense, 0);
        let senders = lamina.install(&mut brain).unwrap();
        let layout = Layout::new();
        let mut photo = lamina.phototransduction(&layout, Some(&senders));
        assert_eq!(photo.column_count(), 3);
        assert_eq!(photo.current(0.0), 0.0);
        let c_mid = photo.current(0.25);
        assert!((c_mid - 15.0).abs() < 1e-12);
        assert!(photo.current(1.0) > c_mid);

        let mut sensors = vec![0.0; layout.sensor_count()];
        let slot_1 = layout
            .slot("ommatidium", &format!("right.{}", ommatidium(1, 1)))
            .unwrap();
        let slot_3 = layout
            .slot("ommatidium", &format!("right.{}", ommatidium(1, 3)))
            .unwrap();
        sensors[slot_1] = 0.25;
        sensors[slot_3] = 1.0;

        photo
            .apply(&mut brain, &sensors, Condition::Intact)
            .unwrap();
        // Column 01_01: rows 0..=6 (six R1-R6 + one R7) receive 15.0 mV.
        for row in 0..=6 {
            assert!((brain.current(row) - 15.0).abs() < 1e-12);
        }
        // Column 01_03: no real PRs, stand-in sender 1 receives 24.0 mV.
        assert!((brain.sender_current(1).unwrap() - 24.0).abs() < 1e-12);
        // Column 01_02: dark -> 0.0 mV on PRs and sender 0.
        assert_eq!(brain.current(7), 0.0);
        assert_eq!(brain.sender_current(0).unwrap(), 0.0);

        // BlankInput suppresses all photoreceptor and sender currents.
        photo
            .apply(&mut brain, &sensors, Condition::BlankInput)
            .unwrap();
        assert_eq!(brain.current(0), 0.0);
        assert_eq!(brain.sender_current(1).unwrap(), 0.0);

        // SidesCrossed reads the left eye's slot for right-eye columns.
        let left_slot_1 = layout
            .slot("ommatidium", &format!("left.{}", ommatidium(1, 1)))
            .unwrap();
        sensors[slot_1] = 0.0;
        sensors[left_slot_1] = 1.0;
        photo
            .apply(&mut brain, &sensors, Condition::SidesCrossed)
            .unwrap();
        assert!((brain.current(0) - 24.0).abs() < 1e-12);

        // FrozenInput locks to the first tick's values.
        photo.reset(&mut brain).unwrap();
        assert_eq!(brain.current(0), 0.0);
        sensors[slot_1] = 0.25;
        photo
            .apply(&mut brain, &sensors, Condition::FrozenInput)
            .unwrap();
        assert!((brain.current(0) - 15.0).abs() < 1e-12);
        sensors[slot_1] = 0.0;
        photo
            .apply(&mut brain, &sensors, Condition::FrozenInput)
            .unwrap();
        assert!((brain.current(0) - 15.0).abs() < 1e-12);
    }
}
