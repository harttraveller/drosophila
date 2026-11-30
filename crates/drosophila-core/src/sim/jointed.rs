//! A body with jointed legs, moved by the physics engine: the second body.
//!
//! The reduced body ([`super::ReducedBody`]) takes commands such as "walk
//! forwards" and carries them out by rule. This one takes a drive for each
//! muscle group of each leg and lets physics say what happens: whether the fly
//! stands, steps or falls is then the nervous system's doing. It is for
//! research on the motor system; the reduced body remains what a robot is
//! driven through. Neither replaces the other.
//!
//! **The legs.** A leg has the flybody model's eleven hinges, sizes and masses
//! (`bodies/fly-legs.json`, written by `uv run body-model`): three hinges
//! where the coxa meets the body, two where the femur meets the coxa, one at
//! the tibia, one at the tarsus and four along it. The first six are driven,
//! each by a pair of muscle groups of the channel list:
//!
//! | Hinge (the model's name) | Positive drive | Negative drive | Read back as |
//! |---|---|---|---|
//! | `coxa_abduct` | `leg_hinge_muscle` `coxa_abduct_pos` | `coxa_abduct_neg` | `leg_hinge_angle` `coxa_abduct` |
//! | `coxa_twist` | `leg_hinge_muscle` `coxa_twist_pos` | `coxa_twist_neg` | `leg_hinge_angle` `coxa_twist` |
//! | `coxa` | `leg_hinge_muscle` `coxa_pos` | `coxa_neg` | `leg_joint_angle` `coxa` |
//! | `femur_twist` | `leg_hinge_muscle` `femur_twist_pos` | `femur_twist_neg` | `leg_hinge_angle` `femur_twist` |
//! | `femur` | `leg_muscle` `lift` | `depress` | `leg_joint_angle` `femur` |
//! | `tibia` | `leg_muscle` `flex` | `extend` | `leg_joint_angle` `tibia` |
//!
//! A positive angle is the model's, but at the femur and the tibia, which
//! are turned so that positive is the movement the first channels name
//! (lifting, flexing). What a hinge of the coxa does to the foot differs
//! between the three pairs of legs: in the front legs `coxa` swings the foot
//! forwards and up, in the middle legs it is `coxa_twist` that swings it
//! forwards. So those hinges have no movement's name, and `leg_muscle`'s
//! `protract` and `retract` are not read by this body.
//!
//! The five joints of the tarsus are sprung and not driven.
//!
//! **Stand-ins, declared** (`deviations.md`, section 8):
//!
//! - **A muscle group is a source of torque with a top speed**: torque in
//!   proportion to its drive, falling off with the speed at which the joint
//!   moves its way. This is the plainest reduction of what a muscle does
//!   ([`Muscles`]). It has no stiffness of its own: nothing here holds a
//!   posture. With every motor neuron silent the joints give until something
//!   stops them, and the body settles on the stops at the ends of its leg
//!   joints' ranges and on its underside.
//! - **Each hinge has a pair of muscle groups of its own.** A fly's muscles
//!   pull across a joint, not about one axis of a model of it.
//! - **A joint of several hinges is hinges one after another**, as the
//!   flybody model has it: three for the joint at the body, which in the fly
//!   is one joint that turns three ways.
//! - **Everything that is not a leg is one rigid part.** The proboscis, the
//!   wings' postures, the reserves and what else the reduced body keeps are
//!   kept here by the same code.
//!
//! **Not carried out by this body**: `walk_forward` and the other walking
//! commands (the legs are what walks), and jump, take-off, landing and flight.
//! It says so in [`Body::engineered`].

use super::body::{Anatomy, Body, Ground, Mode, Parts, ReducedBody, STEP, State};
use crate::harness::Layout;
use crate::physics::{Drive, Engine, Mechanism, quaternion_of};

/// The jointed body's description, made from the flybody model.
pub(super) const FLY: &str = include_str!("../../bodies/fly-legs.json");

/// The step of the physics, seconds.
pub const PHYSICS_STEP: f64 = 1.0e-4;

const LEGS: [&str; 6] = ["LF", "LM", "LH", "RF", "RM", "RH"];
/// A driven hinge of a leg: its link's name; the channel and the elements of
/// the muscle group that turns it its positive way and of the one that turns
/// it back; and the channels and the element its angle and speed are read
/// back under.
struct Driven {
    hinge: &'static str,
    muscle: (&'static str, &'static str, &'static str),
    sense: (&'static str, &'static str, &'static str),
}

const fn hinge(
    hinge: &'static str,
    muscle: (&'static str, &'static str, &'static str),
    sense: (&'static str, &'static str, &'static str),
) -> Driven {
    Driven {
        hinge,
        muscle,
        sense,
    }
}

const MORE: (&str, &str) = ("leg_hinge_angle", "leg_hinge_velocity");
const FIRST: (&str, &str) = ("leg_joint_angle", "leg_joint_velocity");

/// The driven hinges of a leg, outwards.
const JOINTS: [Driven; DRIVEN] = [
    hinge(
        "coxa_abduct",
        ("leg_hinge_muscle", "coxa_abduct_pos", "coxa_abduct_neg"),
        (MORE.0, MORE.1, "coxa_abduct"),
    ),
    hinge(
        "coxa_twist",
        ("leg_hinge_muscle", "coxa_twist_pos", "coxa_twist_neg"),
        (MORE.0, MORE.1, "coxa_twist"),
    ),
    hinge(
        "coxa",
        ("leg_hinge_muscle", "coxa_pos", "coxa_neg"),
        (FIRST.0, FIRST.1, "coxa"),
    ),
    hinge(
        "femur_twist",
        ("leg_hinge_muscle", "femur_twist_pos", "femur_twist_neg"),
        (MORE.0, MORE.1, "femur_twist"),
    ),
    hinge(
        "femur",
        ("leg_muscle", "lift", "depress"),
        (FIRST.0, FIRST.1, "femur"),
    ),
    hinge(
        "tibia",
        ("leg_muscle", "flex", "extend"),
        (FIRST.0, FIRST.1, "tibia"),
    ),
];

/// How many hinges of a leg are driven.
pub const DRIVEN: usize = 6;

/// The names of a leg's driven hinges, outwards: with a leg's name and a
/// full stop before it, each is a link of the body's description.
pub const HINGES: [&str; DRIVEN] = [
    JOINTS[0].hinge,
    JOINTS[1].hinge,
    JOINTS[2].hinge,
    JOINTS[3].hinge,
    JOINTS[4].hinge,
    JOINTS[5].hinge,
];

/// What a muscle group does with its drive. A stand-in: see the module's
/// documentation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Muscles {
    /// The torque of a muscle group at full drive on a joint that is not
    /// moving, mg mm^2/s^2. Hand-set: 20,000 is 20 micronewton millimetres,
    /// about six times what a leg needs to carry its share of the body.
    pub strength: f64,
    /// The speed at which a fully driven muscle group's torque has fallen to
    /// nothing, rad/s. Hand-set.
    pub top_speed: f64,
}

impl Default for Muscles {
    fn default() -> Self {
        Self {
            strength: 2.0e4,
            top_speed: 100.0,
        }
    }
}

/// Where this body's channels are among the sensor and actuator values.
#[derive(Debug, Clone)]
struct Slots {
    /// For each leg and driven joint: the muscle group that turns it its
    /// positive way and the one that turns it back.
    muscle: [[(usize, usize); DRIVEN]; 6],
    angle: [[usize; DRIVEN]; 6],
    speed: [[usize; DRIVEN]; 6],
    phase: [usize; 6],
}

/// The body with jointed legs. See the module's documentation.
#[derive(Debug, Clone)]
pub struct JointedBody {
    /// Everything that is not legs or getting about, and the state the world
    /// reads.
    rest: ReducedBody,
    engine: Engine,
    pub muscles: Muscles,
    /// For each leg and driven joint, its link.
    driven: [[usize; DRIVEN]; 6],
    /// How high the root's centre is above the floor when the fly stands in
    /// the pose it is made in.
    standing: f64,
    slots: Slots,
    drives: Vec<Drive>,
    /// The place and heading last written to the state, to tell when the
    /// world has moved the body.
    written: ([f64; 3], f64),
    start: ([f64; 3], f64),
    actuator_count: usize,
}

/// How the jointed body stands when it is made: what a picture of it needs
/// to draw it standing, and to draw a body that gives no places as a fly.
#[derive(Debug, Clone, PartialEq)]
pub struct Stance {
    /// How high the root's origin is above the floor.
    pub height: f64,
    /// Each link in the order of the body's description, with its origin in
    /// the root's frame. A link's axes are the root's while it stands.
    pub links: Vec<(String, [f64; 3])>,
}

/// How high the root's origin is above a floor that the lowest foot just
/// touches, with the engine as it is placed.
fn height_of(engine: &Engine) -> f64 {
    (0..6)
        .map(|foot| engine.mechanism().pads[foot].radius - engine.pad(foot)[2])
        .fold(f64::NEG_INFINITY, f64::max)
}

/// A heading as a quaternion about the upright axis.
fn facing(yaw: f64) -> [f64; 4] {
    let (sin, cos) = crate::physics::sin_cos(yaw / 2.0);
    [cos, 0.0, 0.0, sin]
}

impl JointedBody {
    /// The stand-ins this body is made with: a name and what it is. They are
    /// listed in `deviations.md`, section 8.
    pub const STAND_INS: [(&'static str, &'static str); 2] = [
        (
            "muscles",
            "each group a torque in proportion to its drive that falls off with speed",
        ),
        (
            "jointed legs",
            "with a pair of muscle groups to each hinge and no muscle at the tarsus",
        ),
    ];
    /// Of the reduced body's parts, the ones that act on this body.
    pub const SWITCHED: [&'static str; 2] = ["energy", "walk_urge"];

    /// A body standing at a position, facing along `yaw`, with every muscle
    /// at rest.
    ///
    /// # Panics
    /// If the body's description in the crate is not a sound mechanism, or
    /// the channel list lacks a channel this body uses. Neither depends on
    /// what is passed in.
    pub fn new(layout: &Layout, position: [f64; 3], yaw: f64) -> Self {
        let mechanism = Mechanism::from_json(FLY).expect("the body in the crate is sound");
        let link = |leg: usize, joint: usize| {
            mechanism
                .link(&format!("{}.{}", LEGS[leg], JOINTS[joint].hinge))
                .expect("every leg has its driven hinges")
        };
        let driven = std::array::from_fn(|leg| std::array::from_fn(|joint| link(leg, joint)));
        let slot = |channel: &str, element: String| {
            layout
                .slot(channel, &element)
                .unwrap_or_else(|| panic!("the channel list has {channel} {element}"))
        };
        let slots = Slots {
            muscle: std::array::from_fn(|leg| {
                std::array::from_fn(|joint| {
                    let (channel, with, against) = JOINTS[joint].muscle;
                    (
                        slot(channel, format!("{}.{with}", LEGS[leg])),
                        slot(channel, format!("{}.{against}", LEGS[leg])),
                    )
                })
            }),
            angle: std::array::from_fn(|leg| {
                std::array::from_fn(|joint| {
                    let (channel, _, element) = JOINTS[joint].sense;
                    slot(channel, format!("{}.{element}", LEGS[leg]))
                })
            }),
            speed: std::array::from_fn(|leg| {
                std::array::from_fn(|joint| {
                    let (_, channel, element) = JOINTS[joint].sense;
                    slot(channel, format!("{}.{element}", LEGS[leg]))
                })
            }),
            phase: std::array::from_fn(|leg| slot("leg_phase", LEGS[leg].to_owned())),
        };
        let joints = mechanism.links.len();
        let mut engine = Engine::new(mechanism).expect("the body in the crate is sound");
        // How high it stands: its lowest foot just touching.
        let standing = height_of(&engine);
        let mut body = Self {
            rest: ReducedBody::new(layout, position, yaw),
            engine: {
                engine.floor = 0.0;
                engine
            },
            muscles: Muscles::default(),
            driven,
            standing,
            slots,
            drives: vec![Drive::default(); joints],
            written: (position, yaw),
            start: (position, yaw),
            actuator_count: layout.actuator_count(),
        };
        body.stand_at(position, yaw);
        body
    }

    /// How the body stands when it is made. It does not depend on a fly.
    ///
    /// # Panics
    /// If the body's description in the crate is not a sound mechanism.
    pub fn stance() -> Stance {
        let mechanism = Mechanism::from_json(FLY).expect("the body in the crate is sound");
        let engine = Engine::new(mechanism).expect("the body in the crate is sound");
        let root = engine.body(0).1;
        let links = engine
            .mechanism()
            .links
            .iter()
            .enumerate()
            .map(|(index, link)| {
                let at = engine.body(index + 1).1;
                (
                    link.name.clone(),
                    std::array::from_fn(|axis| at[axis] - root[axis]),
                )
            })
            .collect();
        Stance {
            height: height_of(&engine),
            links,
        }
    }

    /// Puts it standing at a position, at rest.
    fn stand_at(&mut self, position: [f64; 3], yaw: f64) {
        let angles = vec![0.0; self.drives.len()];
        self.engine
            .place(
                [position[0], position[1], position[2] + self.standing],
                facing(yaw),
                &angles,
            )
            .expect("one angle for each joint");
        self.write_state([0.0; 6], [0.0; 6]);
    }

    /// The body's parts that can be switched. Only the reserve of energy and
    /// the walking urge it may report have any effect on this body.
    pub fn parts(&self) -> &Parts {
        &self.rest.parts
    }

    pub fn parts_mut(&mut self) -> &mut Parts {
        &mut self.rest.parts
    }

    /// The physics behind the body: for reading where every part is.
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Takes the root's place and motion into the state the world reads.
    fn write_state(&mut self, down: [f64; 6], carried: [f64; 6]) {
        let position = self.engine.position();
        let [w, x, y, z] = self.engine.orientation();
        // The body's forward and left axes in the world.
        let forward = [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y + w * z),
            2.0 * (x * z - w * y),
        ];
        let left_up = 2.0 * (y * z + w * x);
        let (turning, moving) = self.engine.velocity();
        let axes = self.engine.body(0).0;
        let velocity: [f64; 3] = std::array::from_fn(|axis| {
            axes[axis][0] * moving[0] + axes[axis][1] * moving[1] + axes[axis][2] * moving[2]
        });
        let state = &mut self.rest.state;
        // The state's height is above where it stands, as the reduced body's is.
        state.position = [position[0], position[1], position[2] - self.standing];
        state.velocity = velocity;
        state.yaw = forward[1].atan2(forward[0]);
        // Nose down and left side down are positive; match eye::rotation's
        // Z-Y-(-X) convention across all pitch angles and inverted poses.
        state.pitch = (-forward[2]).clamp(-1.0, 1.0).asin();
        state.roll = (-left_up).atan2(axes[2][2]);
        state.roll_rate = -turning[0];
        state.pitch_rate = turning[1];
        state.yaw_rate = turning[2];
        let (sin, cos) = state.yaw.sin_cos();
        state.speed = velocity[0] * cos + velocity[1] * sin;
        state.side_speed = velocity[1] * cos - velocity[0] * sin;
        state.mode = Mode::Ground;
        state.contact = down;
        state.load = carried;
        self.written = (state.position, state.yaw);
    }
}

impl Body for JointedBody {
    fn act(&mut self, actuators: &[f64], ms: f64, ground: &dyn Ground) {
        assert_eq!(
            actuators.len(),
            self.actuator_count,
            "one value per element of every actuator channel"
        );
        // What is not legs, by the reduced body's own code and at its step.
        for _ in 0..(ms / 1000.0 / STEP).round().max(1.0) as u32 {
            self.rest.postures(actuators);
            self.rest.spend(0.0);
            self.rest.state.time += STEP;
        }
        // If the world has moved the body since the last tick, the physics
        // follows.
        let state = &self.rest.state;
        if (state.position, state.yaw) != self.written {
            let position = [
                state.position[0],
                state.position[1],
                state.position[2] + self.standing,
            ];
            let turn = state.yaw - self.written.1;
            let [w, x, y, z] = self.engine.orientation();
            let [c, _, _, s] = facing(turn);
            // The turn is about the world's upright axis: it goes on the left.
            let turned = [c * w - s * z, c * x - s * y, c * y + s * x, c * z + s * w];
            self.engine.set_root(position, turned);
        }
        self.engine.floor = ground.height(self.rest.state.position[0], self.rest.state.position[1]);

        // Each driven joint's pair of muscle groups, as one drive.
        let Muscles {
            strength,
            top_speed,
        } = self.muscles;
        for leg in 0..6 {
            for joint in 0..DRIVEN {
                let (with, against) = self.slots.muscle[leg][joint];
                let with = actuators[with].clamp(0.0, 1.0);
                let against = actuators[against].clamp(0.0, 1.0);
                self.drives[self.driven[leg][joint]] = Drive {
                    torque: strength * (with - against),
                    damping: strength / top_speed * (with + against),
                    ..Drive::default()
                };
            }
        }

        let steps = (ms / 1000.0 / PHYSICS_STEP).round().max(1.0) as u32;
        let weight = self.engine.mechanism().mass() * -self.engine.gravity[2];
        let mut down = [0.0; 6];
        let mut carried = [0.0; 6];
        let before_velocity = self.rest.state.velocity;
        for _ in 0..steps {
            self.engine.step(PHYSICS_STEP, &self.drives);
            for foot in 0..6 {
                let pressed = self.engine.pressed(foot)[2];
                if pressed > 0.0 {
                    down[foot] += 1.0;
                    carried[foot] += pressed / weight;
                }
            }
        }
        let steps_f = f64::from(steps);
        self.write_state(
            down.map(|count| count / steps_f),
            carried.map(|sum| sum / steps_f),
        );
        // Proper acceleration felt by the root, in the body's own frame (mm/s^2).
        let elapsed = steps_f * PHYSICS_STEP;
        let axes = self.engine.body(0).0;
        let after_velocity = self.rest.state.velocity;
        let felt_world = [
            (after_velocity[0] - before_velocity[0]) / elapsed - self.engine.gravity[0],
            (after_velocity[1] - before_velocity[1]) / elapsed - self.engine.gravity[1],
            (after_velocity[2] - before_velocity[2]) / elapsed - self.engine.gravity[2],
        ];
        self.rest.state.felt = std::array::from_fn(|col| {
            axes[0][col] * felt_world[0]
                + axes[1][col] * felt_world[1]
                + axes[2][col] * felt_world[2]
        });
    }

    fn sense(&self, sensors: &mut [f64]) {
        self.rest.sense(sensors);
        let (angles, speeds) = (self.engine.angles(), self.engine.speeds());
        for leg in 0..6 {
            // This body has no stepping cycle of its own to report.
            sensors[self.slots.phase[leg]] = 0.0;
            for joint in 0..DRIVEN {
                let link = self.driven[leg][joint];
                sensors[self.slots.angle[leg][joint]] = angles[link];
                sensors[self.slots.speed[leg][joint]] = speeds[link];
            }
        }
    }

    fn state(&self) -> &State {
        &self.rest.state
    }

    fn state_mut(&mut self) -> &mut State {
        &mut self.rest.state
    }

    fn anatomy(&self) -> Anatomy {
        // The head and the mouth by the reduced body's geometry; the feet
        // where the legs have put them.
        let mut anatomy = self.rest.anatomy();
        anatomy.feet = std::array::from_fn(|foot| self.engine.pad(foot));
        anatomy.feet_down = self.rest.state.contact;
        anatomy
    }

    fn reset(&mut self) {
        self.rest.reset();
        let (position, yaw) = self.start;
        self.stand_at(position, yaw);
    }

    fn hash(&self) -> u64 {
        self.rest.hash() ^ self.engine.hash().rotate_left(17)
    }

    fn poses(&self, out: &mut Vec<[f64; 7]>) {
        for body in 0..=self.drives.len() {
            let (axes, at) = self.engine.body(body);
            let [w, x, y, z] = quaternion_of(&axes);
            out.push([at[0], at[1], at[2], w, x, y, z]);
        }
    }

    fn engineered(&self) -> Vec<String> {
        let mut out = vec![
            "stand-in: muscles, each group a torque in proportion to its drive that falls off with speed".to_owned(),
            "stand-in: jointed legs with a pair of muscle groups to each hinge and no muscle at the tarsus".to_owned(),
            "this body does not carry out the walking commands, a jump, a take-off, a landing or flight".to_owned(),
        ];
        // Of the reduced body's parts, the reserve and the urge it may report
        // are the ones that act here.
        let parts = &self.rest.parts;
        if parts.energy {
            out.push("stand-in: energy, a reserve that falls with time".to_owned());
        }
        if let Some(urge) = parts.walk_urge {
            out.push(format!(
                "supplied behaviour: the body reports a walking urge of {urge} on `walk_drive`"
            ));
        }
        out
    }
}
