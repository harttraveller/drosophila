//! A body as data: a free rigid part with a tree of hinged parts on it, and
//! the points of it that can touch the ground.
//!
//! Lengths are millimetres, masses milligrams, times seconds, angles radians.
//! Force is then mg mm/s^2 (a nanonewton) and torque mg mm^2/s^2. These are
//! the units in which a fly's numbers are of ordinary size.
//!
//! Bodies are numbered: 0 is the root, and link `i` is body `i + 1`. A link's
//! frame has its origin at its joint and, with the joint at zero, the same
//! axes as its parent's frame.
//!
//! A joint that turns about more than one axis is made of hinges one after
//! another at one place. The links between them are **only joints**: they
//! have no mass and no rotational inertia, and the part that turns is the
//! link at the end of them. Such a link must have a link hanging from it.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::spatial::{M3, V3, add, dot, mm, mv, rotation};

/// Something wrong with a mechanism or with what an engine was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicsError(pub String);

impl fmt::Display for PhysicsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "physics: {}", self.0)
    }
}

impl std::error::Error for PhysicsError {}

/// The joint that holds a link to its parent: a hinge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hinge {
    /// Where the joint is, in the parent's frame.
    pub at: V3,
    /// The axis it turns about, a unit vector in the parent's frame (and, the
    /// frames being aligned at zero, in the link's). A positive angle turns
    /// the link about it by the right-hand rule.
    pub axis: V3,
    /// The least and the greatest angle. Beyond them a stop pushes back.
    #[serde(default)]
    pub range: Option<[f64; 2]>,
    /// A spring towards `rest`, torque per radian, and a damper, torque per
    /// radian per second.
    #[serde(default)]
    pub spring: f64,
    #[serde(default)]
    pub rest: f64,
    #[serde(default)]
    pub damper: f64,
    /// Inertia added to the joint that no part has: what the published fly
    /// bodies use to stay stable. 0 unless a body is copied from one of them.
    #[serde(default)]
    pub armature: f64,
}

/// One hinged part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub name: String,
    /// The body it hangs from: 0 for the root, or a link before this one.
    pub parent: usize,
    pub joint: Hinge,
    pub mass: f64,
    /// Its centre of mass, in its own frame.
    pub centre: V3,
    /// Its rotational inertia about that centre, in its own frame.
    pub inertia: M3,
}

/// A point of a body that can touch the ground: a small sphere.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pad {
    pub name: String,
    pub body: usize,
    /// Its centre, in the body's frame.
    pub at: V3,
    pub radius: f64,
}

/// The free part everything hangs from. Its frame's origin is its centre of
/// mass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Root {
    pub mass: f64,
    /// Its rotational inertia about its centre, in its own frame.
    pub inertia: M3,
}

/// A body. See the module's documentation. With no link it is one loose
/// rigid thing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mechanism {
    pub name: String,
    #[serde(default)]
    pub about: String,
    pub root: Root,
    #[serde(default)]
    pub links: Vec<Link>,
    #[serde(default)]
    pub pads: Vec<Pad>,
}

/// Whether `low` is a number below the number `high`. False if either is not
/// a number.
fn ordered(low: f64, high: f64) -> bool {
    low < high
}

impl Mechanism {
    pub fn from_json(json: &str) -> Result<Self, PhysicsError> {
        let mechanism: Self =
            serde_json::from_str(json).map_err(|error| PhysicsError(error.to_string()))?;
        mechanism.check()?;
        Ok(mechanism)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a mechanism is plain data") + "\n"
    }

    /// Whether it is something an engine can move: every part has mass and a
    /// rotational inertia (or is only a joint, with a link hanging from it),
    /// every link hangs from a body before it, every axis is a unit vector,
    /// every pad is on a body there is.
    pub fn check(&self) -> Result<(), PhysicsError> {
        let wrong = |what: String| Err(PhysicsError(format!("{}: {what}", self.name)));
        let solid = |mass: f64, inertia: &M3| {
            mass.is_finite()
                && mass > 0.0
                && (0..3).all(|axis| inertia[axis][axis].is_finite() && inertia[axis][axis] > 0.0)
        };
        if !solid(self.root.mass, &self.root.inertia) {
            return wrong("the root needs a mass and a rotational inertia".to_owned());
        }
        for (index, link) in self.links.iter().enumerate() {
            // A link that is only a joint has neither mass nor inertia, and
            // something hangs from it.
            let only_a_joint = link.mass == 0.0
                && link.inertia.iter().flatten().all(|&value| value == 0.0)
                && self.links.iter().any(|other| other.parent == index + 1);
            if !only_a_joint && !solid(link.mass, &link.inertia) {
                return wrong(format!(
                    "{} needs a mass and a rotational inertia, or to be only a joint with a link hanging from it",
                    link.name
                ));
            }
            if link.parent > index {
                return wrong(format!(
                    "{} hangs from a body that comes after it",
                    link.name
                ));
            }
            if (dot(link.joint.axis, link.joint.axis) - 1.0).abs() > 1e-9 {
                return wrong(format!("the axis of {} is not a unit vector", link.name));
            }
            if link
                .joint
                .range
                .is_some_and(|[low, high]| !ordered(low, high))
            {
                return wrong(format!("the range of {} is empty", link.name));
            }
            let joint = &link.joint;
            if [joint.spring, joint.damper, joint.armature]
                .iter()
                .any(|&value| !ordered(-f64::MIN_POSITIVE, value))
            {
                return wrong(format!(
                    "{} has a negative spring, damper or armature",
                    link.name
                ));
            }
        }
        for pad in &self.pads {
            if pad.body > self.links.len() || !ordered(0.0, pad.radius) {
                return wrong(format!(
                    "the pad {} is on no body, or has no size",
                    pad.name
                ));
            }
        }
        Ok(())
    }

    /// The mass of the whole.
    pub fn mass(&self) -> f64 {
        self.root.mass + self.links.iter().map(|link| link.mass).sum::<f64>()
    }

    /// The place of the link of this name among the links.
    pub fn link(&self, name: &str) -> Option<usize> {
        self.links.iter().position(|link| link.name == name)
    }

    /// Where every body is with the root at a place and every joint at an
    /// angle: for each, its axes (as columns) and its origin, in the frame the
    /// root's are given in. `out` is given one entry for each body, the root
    /// first.
    ///
    /// # Panics
    /// If the number of angles is not the number of joints.
    pub fn placed(&self, root: (M3, V3), angles: &[f64], out: &mut Vec<(M3, V3)>) {
        assert_eq!(angles.len(), self.links.len(), "one angle for each joint");
        out.clear();
        out.push(root);
        for (link, &angle) in self.links.iter().zip(angles) {
            let (axes, origin) = out[link.parent];
            out.push((
                mm(&axes, &rotation(link.joint.axis, angle)),
                add(origin, mv(&axes, link.joint.at)),
            ));
        }
    }
}

/// The names of a hexapod's legs: left then right, front to hind.
pub const LEGS: [&str; 6] = ["LF", "LM", "LH", "RF", "RM", "RH"];
/// The three joints of a leg that are driven: at the body, swinging the leg
/// forwards; lifting the femur; bending the tibia down.
pub const JOINTS: [&str; 3] = ["protract", "lift", "flex"];

/// A six-legged test body, described by a few numbers, from which a
/// [`Mechanism`] is made.
///
/// This is the test fly of the physics comparison (`body-physics.md`): a
/// body of 0.9 mg with legs of three thin rods. It is much simpler than a
/// fly and is for testing the engine, not for studying walking. With
/// `tarsal` segments its lightest part is as light as a real fly's.
#[derive(Debug, Clone, PartialEq)]
pub struct Hexapod {
    pub body_mass: f64,
    /// The body's rotational inertia about its own axes.
    pub body_inertia: V3,
    /// For each leg: where its hip is, and the direction it points in from
    /// above, radians from the body's x axis.
    pub hips: [(V3, f64); 6],
    /// Lengths and masses of the coxa, the femur and the tibia.
    pub lengths: [f64; 3],
    pub masses: [f64; 3],
    pub rod_radius: f64,
    pub foot_radius: f64,
    /// The angles at which it stands, and the range of each joint.
    pub stand: [f64; 3],
    pub ranges: [[f64; 2]; 3],
    /// Lengths of sprung segments after the tibia, each of `tarsal_mass`,
    /// with this spring and damper at each of their joints.
    pub tarsal: Vec<f64>,
    pub tarsal_mass: f64,
    pub tarsal_spring: f64,
    pub tarsal_damper: f64,
    /// Spheres on the body that touch the ground if it falls: centre and
    /// radius.
    pub belly: Vec<(V3, f64)>,
}

impl Hexapod {
    /// The test fly, with legs of three segments: 18 joints.
    pub fn simple() -> Self {
        let hip = |x: f64, y: f64, azimuth: f64| ([x, y, -0.15], azimuth);
        Self {
            body_mass: 0.9,
            body_inertia: [0.065_25, 0.310_05, 0.317_70],
            hips: [
                hip(0.45, 0.30, 0.8727),
                hip(0.0, 0.35, std::f64::consts::FRAC_PI_2),
                hip(-0.45, 0.30, 2.2689),
                hip(0.45, -0.30, -0.8727),
                hip(0.0, -0.35, -std::f64::consts::FRAC_PI_2),
                hip(-0.45, -0.30, -2.2689),
            ],
            lengths: [0.3, 0.7, 1.1],
            masses: [0.004, 0.006, 0.004],
            rod_radius: 0.04,
            foot_radius: 0.03,
            stand: [0.0, 0.5, 1.7],
            ranges: [[-0.8, 0.8], [-0.5, 1.4], [0.2, 2.6]],
            tarsal: Vec::new(),
            tarsal_mass: 5.0e-5,
            tarsal_spring: 1.0e4,
            tarsal_damper: 200.0,
            belly: vec![
                ([0.0; 3], 0.4),
                ([0.8, 0.0, 0.0], 0.35),
                ([-0.8, 0.0, 0.0], 0.35),
            ],
        }
    }

    /// The test fly with the far end of a real leg: a tibia of the flybody
    /// model's length and mass with the first tarsal segment fixed to it, and
    /// four more tarsal segments of 0.00005 mg on sprung hinges, with that
    /// model's spring and damper. 42 joints; the body is 18,000 times its
    /// lightest part.
    pub fn with_tarsi() -> Self {
        let mut hexapod = Self::simple();
        hexapod.lengths[2] = 0.75;
        hexapod.masses[2] = 0.0021;
        hexapod.tarsal = vec![0.136, 0.091, 0.091, 0.091];
        hexapod
    }

    /// How far below a hip its foot's centre is when the fly stands.
    pub fn drop(&self) -> f64 {
        let far = self.lengths[2] + self.tarsal.iter().sum::<f64>();
        -(self.lengths[1] * self.stand[1].sin() + far * (self.stand[1] - self.stand[2]).sin())
    }

    /// The height of the body's centre when it stands with its feet just
    /// touching the ground.
    pub fn standing_height(&self) -> f64 {
        self.drop() - self.hips[0].0[2] + self.foot_radius
    }

    /// The mechanism. Its joints are named by leg and joint, `LF.protract`,
    /// and the tarsal ones `LF.tarsus2` onwards; its feet by leg.
    pub fn build(&self) -> Mechanism {
        let rod = |mass: f64, length: f64, along: V3| {
            let across = mass * length * length / 12.0;
            let round = mass * self.rod_radius * self.rod_radius / 2.0;
            let mut inertia = [[0.0; 3]; 3];
            for (a, row) in inertia.iter_mut().enumerate() {
                for (b, value) in row.iter_mut().enumerate() {
                    *value =
                        (round - across) * along[a] * along[b] + if a == b { across } else { 0.0 };
                }
            }
            inertia
        };
        let mut links = Vec::new();
        let mut pads = Vec::new();
        for (leg, &(hip, azimuth)) in self.hips.iter().enumerate() {
            let side = if hip[1] >= 0.0 { 1.0 } else { -1.0 };
            let (sin, cos) = super::exact::sin_cos(azimuth);
            let out = [cos, sin, 0.0];
            // Positive protraction swings the leg forwards on both sides;
            // positive lift raises the femur; positive flexion bends the
            // tibia down.
            let axes = [[0.0, 0.0, -side], [sin, -cos, 0.0], [-sin, cos, 0.0]];
            let per = 3 + self.tarsal.len();
            let mut before = 0.0;
            for part in 0..per {
                let (mass, length) = if part < 3 {
                    (self.masses[part], self.lengths[part])
                } else {
                    (self.tarsal_mass, self.tarsal[part - 3])
                };
                let name = if part < 3 {
                    format!("{}.{}", LEGS[leg], JOINTS[part])
                } else {
                    format!("{}.tarsus{}", LEGS[leg], part - 1)
                };
                let joint = Hinge {
                    at: if part == 0 {
                        hip
                    } else {
                        [out[0] * before, out[1] * before, 0.0]
                    },
                    axis: axes[part.min(2)],
                    range: (part < 3).then(|| self.ranges[part]),
                    spring: if part < 3 { 0.0 } else { self.tarsal_spring },
                    rest: 0.0,
                    damper: if part < 3 { 0.0 } else { self.tarsal_damper },
                    armature: 0.0,
                };
                links.push(Link {
                    name,
                    parent: if part == 0 { 0 } else { leg * per + part },
                    joint,
                    mass,
                    centre: [out[0] * length / 2.0, out[1] * length / 2.0, 0.0],
                    inertia: rod(mass, length, out),
                });
                before = length;
            }
            pads.push(Pad {
                name: LEGS[leg].to_owned(),
                body: leg * per + per,
                at: [out[0] * before, out[1] * before, 0.0],
                radius: self.foot_radius,
            });
        }
        for (index, &(at, radius)) in self.belly.iter().enumerate() {
            pads.push(Pad {
                name: format!("belly{index}"),
                body: 0,
                at,
                radius,
            });
        }
        let [x, y, z] = self.body_inertia;
        Mechanism {
            name: if self.tarsal.is_empty() {
                "test fly"
            } else {
                "test fly with tarsi"
            }
            .to_owned(),
            about: "A six-legged body for testing the engine. Not a fly: see `body-physics.md`."
                .to_owned(),
            root: Root {
                mass: self.body_mass,
                inertia: [[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z]],
            },
            links,
            pads,
        }
    }

    /// The joint angles at which it stands, one for each link of
    /// [`Hexapod::build`].
    pub fn standing(&self) -> Vec<f64> {
        let per = 3 + self.tarsal.len();
        (0..6 * per)
            .map(|index| {
                if index % per < 3 {
                    self.stand[index % per]
                } else {
                    0.0
                }
            })
            .collect()
    }
}
