//! Rigid-body physics for an articulated animal.
//!
//! An engine of the project's own, written for one job: a body that is a tree
//! of hinged parts on a free part, driven at its joints, standing and walking
//! on a floor. It is not a general physics engine and is not meant to become
//! one (`meta/agent/docs/plan.md`, phase 8, has its scope; `body-physics.md`
//! and `body-engine-review.md` say why it exists and what it was measured
//! against).
//!
//! - [`Mechanism`]: a body as data. [`Hexapod`] makes the six-legged test
//!   body the engine is tested on.
//! - [`Engine`]: one mechanism, stepped. Its module documentation says how.
//! - `exact`: sine and cosine that give the same bits on every machine.
//!
//! Lengths are millimetres, masses milligrams, times seconds.
//!
//! It is checked against MuJoCo, which is not linked: a tool runs the same
//! body and the same commands there and stores the result, and the tests
//! compare (`tools/bodyref`). Its design owes to MuJoCo's documentation the
//! idea of taking stiff forces at the end of the step, and to Featherstone's
//! "Rigid Body Dynamics Algorithms" (2008) the algorithm (from memory).

mod engine;
mod exact;
mod mechanism;
pub(crate) mod spatial;

pub use engine::{Drive, Engine, Ground, Stops};
pub use exact::sin_cos;
pub use mechanism::{Hexapod, Hinge, JOINTS, LEGS, Link, Mechanism, Pad, PhysicsError, Root};
pub use spatial::quaternion_of;
