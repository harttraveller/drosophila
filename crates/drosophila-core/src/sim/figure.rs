//! The fly as it is drawn: the surface of every part of the body.
//!
//! The simulation does not use this. It is here because what a view draws must
//! come from the core, and because the surfaces are given in the frames of the
//! jointed body's parts (`bodies/fly-legs.json`), which are the core's. The
//! file is `bodies/fly-figure.json`, written by `uv run body-figure` from the
//! flybody model's meshes; `bodies/NOTICE.md` says what was taken and changed.
//!
//! A view draws a fly from three things: this figure; where each part is,
//! from [`super::Body::poses`] (for the reduced body, which has no legs, a
//! picture of its gait stand-in: `sim/stepping.rs`); and, for a body that
//! gives no places, how the jointed body stands
//! ([`super::JointedBody::stance`]), so that it can be drawn standing at the
//! place and heading of its state.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The figure's file, as text. A view that only passes it on need not read it.
pub const FLY_FIGURE: &str = include_str!("../../bodies/fly-figure.json");

/// One surface: the triangles of one material on one part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Surface {
    /// The part's name: a link's name, `body` for what is fixed to the root,
    /// or the name of a part that is drawn in a place of its own.
    pub name: String,
    /// The link whose frame the surface is in, or nothing for the root's.
    pub link: String,
    /// What says where a part with places is: `wings` (folded, then spread)
    /// or `proboscis` (from drawn in to put out).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_by: Option<String>,
    /// For a part drawn in its own frame, the places it can be in, in the
    /// frame named by `link`: x, y, z, then a turn as a unit quaternion,
    /// scalar first. In millimetres.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<[f64; 7]>,
    pub material: String,
    /// x, y, z of each corner in turn, in whole numbers of the figure's unit.
    pub vertices: Vec<i32>,
    /// The three corners of each triangle in turn.
    pub triangles: Vec<u32>,
}

/// The fly as it is drawn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Figure {
    pub name: String,
    pub about: String,
    /// Millimetres to one of the whole numbers that vertices are given in.
    pub unit: f64,
    /// How many triangles the source had before it was thinned.
    pub triangles_before: u64,
    /// The colour of each material: red, green, blue, and how opaque.
    pub materials: BTreeMap<String, [f64; 4]>,
    pub parts: Vec<Surface>,
}

impl Figure {
    /// The fly's figure, read from the file in the crate.
    ///
    /// # Panics
    /// If the file in the crate is not a figure, which does not depend on
    /// what is passed in.
    pub fn fly() -> Self {
        serde_json::from_str(FLY_FIGURE).expect("the figure in the crate is sound")
    }
}
