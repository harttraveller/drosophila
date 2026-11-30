//! The simulated body: what a fly does with what its brain asks for, and what it
//! reports back about itself.
//!
//! A body is an interface, [`Body`]: actuator values in, movement, and sensor
//! values about itself out. [`ReducedBody`] is one body. It is reduced-order: it
//! is described by a few whole-body quantities (where it is, which way it
//! faces, how fast it moves, where its legs are in their stepping cycle) and not
//! by joints and the forces on them. The brain's walking commands set its speed
//! and turning directly, and the legs are then stepped at the rate a fly's would
//! at that speed. In flight it is one rigid object pushed by the average force
//! of a wing stroke.
//!
//! Units are millimetres, milligrams and seconds. Angles are radians. The x axis
//! of the world is "east", y is "north" and z is up; a yaw of zero faces along
//! x and a positive yaw turns to the left, as a positive turn command does.
//!
//! What the body adds that neither the connectome nor the published model
//! supplies is declared in [`Parts`], and each part can be switched off. By
//! default the body only carries out what it is asked: nothing in it starts,
//! stops, chooses or times a behaviour.
//!
//! The physical constants are those quoted, with their citations, by the
//! reference projects (`vault/report/plan-research/R2 body world.md`,
//! section 7). They were not checked at the cited papers (open question Q021).

use super::eye::{Rotation, Vector, add, rotation, scale, to_world};
use crate::harness::Layout;
use crate::kernel::hash::StateHasher;

/// The acceleration of gravity, mm/s^2.
pub const GRAVITY: f64 = 9810.0;
/// The length of the body's own step, seconds.
pub const STEP: f64 = 0.001;

const LEGS: [&str; 6] = ["LF", "LM", "LH", "RF", "RM", "RH"];
/// Where each leg is in the stepping cycle relative to the first: the legs move
/// as two tripods, half a cycle apart (LF, LH and RM; LM, RF and RH).
pub(super) const TRIPOD: [f64; 6] = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5];
const GROOMED: [&str; 5] = ["antenna", "head", "front_legs", "abdomen", "wings"];

/// The surface a body stands on.
pub trait Ground {
    /// The height of the ground at a point, mm.
    fn height(&self, x: f64, y: f64) -> f64;
}

/// Level ground at one height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flat(pub f64);

impl Ground for Flat {
    fn height(&self, _x: f64, _y: f64) -> f64 {
        self.0
    }
}

/// What a body is doing as a whole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// On the ground: standing, walking, feeding, grooming.
    Ground,
    /// Pushing off: on the ground still, and in the air when the time is up.
    Launching {
        /// Seconds until the legs leave the ground.
        remaining: f64,
        /// The speed it leaves with, mm/s.
        speed: f64,
        /// The angle above the horizon it leaves at.
        elevation: f64,
        /// The compass direction it leaves in.
        azimuth: f64,
    },
    /// In the air.
    Airborne,
}

/// What the body supplies that the brain does not ask for. Every part is the
/// same for every fly, is declared, and can be switched off.
///
/// There are two kinds, and the difference is the project's rule on fidelity
/// (`AGENTS.md`, "Fidelity before expected behaviour").
///
/// A **stand-in** carries out something the fly does below the level this body
/// resolves: the stepping of the legs once a speed is asked for, the holding of
/// an attitude that is asked for, the keeping of an energy account. It takes no
/// decision for the fly. Stand-ins are on by default.
///
/// A **supplied behaviour** decides something a fly's nervous system decides:
/// that the wings go on beating, when a flight ends, that the fly wants to walk,
/// which way a jump goes. These are off by default. A run that switches one on
/// must say so beside its results, and nothing shown with one on is a result
/// about the fly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parts {
    /// Stand-in. The legs step in a tripod at the rate a fly's would at the
    /// body's speed. Off: the legs are always on the ground and report no phase.
    pub gait: bool,
    /// Stand-in. Pitch and roll in flight are held at their commanded angles.
    /// Off: the commands set the rate of pitch and roll, and nothing rights the
    /// body.
    pub stabiliser: bool,
    /// Stand-in. The energy reserve falls with time, walking and flight.
    pub energy: bool,
    /// Supplied behaviour. The wings beat at the amplitude that holds the body
    /// up, at whatever tilt it is, whenever the brain commands no amplitude.
    /// Off, the default: a fly whose brain commands no wing amplitude comes
    /// down, so a jump is a hop. No harness reads wing power yet (open question
    /// Q024).
    pub hover: bool,
    /// Supplied behaviour. A flight ends after this many seconds if the brain
    /// has not asked to land. `None`, the default: only the brain ends a flight.
    pub flight_seconds: Option<f64>,
    /// Supplied behaviour. The urge to walk the body reports on `walk_drive`.
    /// `None`, the default: the body reports none. A run that wants the walking
    /// drive sets it as an input of its own and says so (`deviations.md`,
    /// section 3).
    pub walk_urge: Option<f64>,
    /// Supplied behaviour. A jump goes to the side the fly is turning to, up to
    /// a right angle from where it faces. Off, the default: a jump goes the way
    /// the body faces, since nothing read from the brain gives a direction
    /// (open question Q008).
    pub jump_steering: bool,
}

impl Default for Parts {
    /// The stand-ins on, every supplied behaviour off.
    fn default() -> Self {
        Self {
            gait: true,
            stabiliser: true,
            energy: true,
            hover: false,
            flight_seconds: None,
            walk_urge: None,
            jump_steering: false,
        }
    }
}

impl Parts {
    /// The name of every part, the stand-ins first.
    pub const NAMES: [&'static str; 7] = [
        "gait",
        "stabiliser",
        "energy",
        "hover",
        "flight_seconds",
        "walk_urge",
        "jump_steering",
    ];

    /// Whether the part of this name is a stand-in (and not a supplied
    /// behaviour), whether it is on, and its number if it has one. `None` if
    /// there is no such part.
    pub fn get(&self, name: &str) -> Option<(bool, bool, Option<f64>)> {
        Some(match name {
            "gait" => (true, self.gait, None),
            "stabiliser" => (true, self.stabiliser, None),
            "energy" => (true, self.energy, None),
            "hover" => (false, self.hover, None),
            "flight_seconds" => (false, self.flight_seconds.is_some(), self.flight_seconds),
            "walk_urge" => (false, self.walk_urge.is_some(), self.walk_urge),
            "jump_steering" => (false, self.jump_steering, None),
            _ => return None,
        })
    }

    /// Switches the part of this name on or off. `flight_seconds` and
    /// `walk_urge` need their number to be switched on.
    pub fn set(&mut self, name: &str, on: bool, value: Option<f64>) -> Result<(), String> {
        let number = |what: &str| match (on, value) {
            (false, _) => Ok(None),
            (true, Some(value)) if value.is_finite() => Ok(Some(value)),
            (true, _) => Err(format!("{name} needs {what} to be switched on")),
        };
        match name {
            "gait" => self.gait = on,
            "stabiliser" => self.stabiliser = on,
            "energy" => self.energy = on,
            "hover" => self.hover = on,
            "flight_seconds" => self.flight_seconds = number("a number of seconds")?,
            "walk_urge" => self.walk_urge = number("a level")?,
            "jump_steering" => self.jump_steering = on,
            _ => return Err(format!("the body has no part called {name}")),
        }
        Ok(())
    }

    /// Every part switched off: the body does only what it is told.
    pub fn none() -> Self {
        Self {
            gait: false,
            stabiliser: false,
            energy: false,
            ..Self::default()
        }
    }

    /// The supplied behaviours that are on, in words. Empty by default. A run
    /// for which this is not empty is not a run of the fly alone.
    pub fn supplied(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.hover {
            out.push(
                "supplied behaviour: hover, a wing amplitude that carries the body when none is \
                 commanded"
                    .to_owned(),
            );
        }
        if let Some(seconds) = self.flight_seconds {
            out.push(format!(
                "supplied behaviour: a flight ends after {seconds} s unless the brain lands sooner"
            ));
        }
        if let Some(urge) = self.walk_urge {
            out.push(format!(
                "supplied behaviour: the body reports a walking urge of {urge} on `walk_drive`"
            ));
        }
        if self.jump_steering {
            out.push(
                "supplied behaviour: a jump goes to the side the fly is turning to".to_owned(),
            );
        }
        out
    }

    /// Every part that is on, in words: the stand-ins, then the supplied
    /// behaviours.
    pub fn declared(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.gait {
            out.push(
                "stand-in: gait, tripod stepping at the rate set by the body's speed".to_owned(),
            );
        }
        if self.stabiliser {
            out.push(
                "stand-in: flight stabiliser, pitch and roll held at their commanded angles"
                    .to_owned(),
            );
        }
        if self.energy {
            out.push(
                "stand-in: energy, a reserve that falls with time, walking and flight".to_owned(),
            );
        }
        out.extend(self.supplied());
        out
    }
}

/// The numbers of the reduced body. Speeds in mm/s, times in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Mass, mg (the flybody model's).
    pub mass: f64,
    /// Walking speed at a forward command of 1 (the top of the measured range).
    pub walk_speed: f64,
    /// Backward speed, as a fraction of forward.
    pub backward: f64,
    /// Sideways speed at a command of 1, as a fraction of forward. Hand-set.
    pub sideways: f64,
    /// Turning rate at a turn command of 1, rad/s (400 degrees per second).
    pub turn_rate: f64,
    /// How quickly speed and turning follow their commands.
    pub speed_lag: f64,
    pub turn_lag: f64,
    /// Below this speed the body stands.
    pub stand_below: f64,
    /// The time a leg is in the air in each step. Constant with speed. The 30 ms is
    /// quoted from a reference project and is not in the article it was traced to
    /// (decision D001 in `vault/decision/`).
    pub swing: f64,
    /// An escape jump: the push, the speed and the angle it leaves at.
    pub jump_push: f64,
    pub jump_speed: f64,
    pub jump_elevation: f64,
    /// A take-off with the wings raised first: slower and gentler.
    pub takeoff_push: f64,
    pub takeoff_speed: f64,
    pub takeoff_elevation: f64,
    /// The most the wings can lift, in body weights.
    pub max_lift: f64,
    /// Air drag on the body, 1/s: its speed decays at this rate with no thrust.
    pub drag: f64,
    /// The largest pitch and roll the commands can ask for.
    pub tilt_limit: f64,
    /// How stiffly the stabiliser holds pitch and roll, rad/s.
    pub stabiliser_rate: f64,
    /// Turning rate in flight at a command of 1, rad/s (500 degrees per second).
    pub flight_turn_rate: f64,
    /// The wing amplitude while coming down to land. Below 1.
    pub landing_amplitude: f64,
    /// How quickly the proboscis and the other postures follow their commands.
    pub posture_lag: f64,
    /// Energy spent per second at rest, at top walking speed, and in hover, as
    /// fractions of a full reserve. Hand-set: no source was found.
    pub rest_cost: f64,
    pub walk_cost: f64,
    pub flight_cost: f64,
    /// Where the parts that meet the world sit on the body.
    pub frame: Frame,
}

/// Where the parts of the reduced body that meet the world sit, in the body's
/// own frame: x forwards, y to the left, z up from the ground it stands on, mm.
/// A point on the left is given; the right is its mirror image.
///
/// Hand-set for a fly about 2.5 mm long. No source was read (open question
/// Q021).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// The height of the middle of the body, and the radius that encloses it.
    pub height: f64,
    pub radius: f64,
    pub eye: Vector,
    pub antenna: Vector,
    pub front_foot: Vector,
    pub middle_foot: Vector,
    pub hind_foot: Vector,
    /// The tip of the proboscis when it is folded away, and how far it moves
    /// when fully out. It reaches the ground at three quarters of the way.
    pub mouth: Vector,
    pub proboscis: Vector,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            height: 0.5,
            radius: 1.25,
            eye: [1.0, 0.2, 0.6],
            antenna: [1.15, 0.15, 0.6],
            front_foot: [1.0, 0.8, 0.0],
            middle_foot: [0.0, 1.2, 0.0],
            hind_foot: [-1.0, 0.9, 0.0],
            mouth: [1.1, 0.0, 0.45],
            proboscis: [0.2, 0.0, -0.6],
        }
    }
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            mass: 0.98,
            walk_speed: 30.0,
            backward: 0.35,
            sideways: 0.3,
            turn_rate: 400.0_f64.to_radians(),
            speed_lag: 0.08,
            turn_lag: 0.15,
            stand_below: 0.5,
            swing: 0.03,
            jump_push: 0.05,
            jump_speed: 600.0,
            jump_elevation: 45.0_f64.to_radians(),
            takeoff_push: 0.1,
            takeoff_speed: 200.0,
            takeoff_elevation: 30.0_f64.to_radians(),
            max_lift: 2.2,
            drag: 8.0,
            tilt_limit: 0.6,
            stabiliser_rate: 30.0,
            flight_turn_rate: 500.0_f64.to_radians(),
            landing_amplitude: 0.9,
            posture_lag: 0.05,
            rest_cost: 1.0e-5,
            walk_cost: 2.0e-5,
            flight_cost: 2.0e-4,
            frame: Frame::default(),
        }
    }
}

/// Everything about a reduced body at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// Seconds since the body was made or reset.
    pub time: f64,
    pub mode: Mode,
    pub position: [f64; 3],
    /// In the world's frame, mm/s. On the ground it follows from the speeds below.
    pub velocity: [f64; 3],
    pub yaw: f64,
    /// Positive is nose down, which in flight pushes the body forwards.
    pub pitch: f64,
    /// Positive is left side down, which in flight pushes the body to the left.
    pub roll: f64,
    pub yaw_rate: f64,
    pub pitch_rate: f64,
    pub roll_rate: f64,
    /// Walking speed along the body and to its left, mm/s.
    pub speed: f64,
    pub side_speed: f64,
    /// Where the first tripod is in its stepping cycle, 0 to 1.
    pub leg_phase: f64,
    /// Per leg, over the last call to [`Body::act`]: the fraction of the time
    /// on the ground, and the mean share of the body's weight carried.
    pub contact: [f64; 6],
    pub load: [f64; 6],
    /// Seconds in the air in the present flight, and whether it is coming down.
    pub flight_time: f64,
    pub landing: bool,
    /// Acceleration felt in the body's frame at the last step, mm/s^2.
    pub felt: [f64; 3],
    pub proboscis: f64,
    pub ingest: f64,
    pub groom: [f64; 5],
    pub wing_extend: [f64; 2],
    pub song: [f64; 2],
    pub foreleg_reach: [f64; 2],
    pub abdomen_bend: f64,
    pub copulate: f64,
    pub wing_threat: f64,
    pub head: [f64; 3],
    pub antenna: [f64; 2],
    /// Reserves, 1 is full.
    pub energy: f64,
    pub water: f64,
    pub crop: f64,
    /// How many times each discrete act has happened.
    pub jumps: u32,
    pub takeoffs: u32,
    pub landings: u32,
    pub lunges: u32,
    pub kicks: u32,
}

impl State {
    fn rest(position: [f64; 3], yaw: f64) -> Self {
        Self {
            time: 0.0,
            mode: Mode::Ground,
            position,
            velocity: [0.0; 3],
            yaw,
            pitch: 0.0,
            roll: 0.0,
            yaw_rate: 0.0,
            pitch_rate: 0.0,
            roll_rate: 0.0,
            speed: 0.0,
            side_speed: 0.0,
            leg_phase: 0.0,
            contact: [1.0; 6],
            load: [1.0 / 6.0; 6],
            flight_time: 0.0,
            landing: false,
            felt: [0.0, 0.0, GRAVITY],
            proboscis: 0.0,
            ingest: 0.0,
            groom: [0.0; 5],
            wing_extend: [0.0; 2],
            song: [0.0; 2],
            foreleg_reach: [0.0; 2],
            abdomen_bend: 0.0,
            copulate: 0.0,
            wing_threat: 0.0,
            head: [0.0; 3],
            antenna: [0.0; 2],
            energy: 1.0,
            water: 1.0,
            crop: 0.0,
            jumps: 0,
            takeoffs: 0,
            landings: 0,
            lunges: 0,
            kicks: 0,
        }
    }

    /// Whether the body is in the air.
    pub fn airborne(&self) -> bool {
        self.mode == Mode::Airborne
    }

    /// The direction the body faces, on the ground plane.
    pub fn heading(&self) -> [f64; 2] {
        let (sin, cos) = self.yaw.sin_cos();
        [cos, sin]
    }
}

/// Where the parts of a body that meet the world are, in the world's frame, mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Anatomy {
    /// The middle of the body, and the radius of a sphere that encloses it:
    /// what the world uses to keep it out of walls and objects.
    pub centre: Vector,
    pub radius: f64,
    /// Which way the head faces: its forward, left and up.
    pub rotation: Rotation,
    /// How the head moves, mm/s, and turns, rad/s.
    pub velocity: Vector,
    pub spin: Vector,
    /// Left, then right.
    pub eyes: [Vector; 2],
    pub antennae: [Vector; 2],
    /// The tips of the legs, in the order LF, LM, LH, RF, RM, RH, and the
    /// fraction of the last tick each was on the ground.
    pub feet: [Vector; 6],
    pub feet_down: [f64; 6],
    /// The tip of the proboscis, wherever it is.
    pub mouth: Vector,
}

/// A body: actuator values in, movement, and sensor values about itself out.
/// The simulation, the harness and the app talk to this and not to a particular
/// body, so that a body with joints can take the reduced one's place.
pub trait Body {
    /// Moves the body through `ms` milliseconds under these actuator values: one
    /// per element of every actuator channel. Events (a jump, a landing) are
    /// taken once, at the start.
    fn act(&mut self, actuators: &[f64], ms: f64, ground: &dyn Ground);

    /// Writes what the body senses about itself into the sensor values: one per
    /// element of every sensor channel. Values it does not measure are left as
    /// they are, for the world to fill.
    fn sense(&self, sensors: &mut [f64]);

    fn state(&self) -> &State;

    /// The body's state, to change: for a world that moves it or feeds it.
    fn state_mut(&mut self) -> &mut State;

    /// Where the parts that meet the world are.
    fn anatomy(&self) -> Anatomy;

    /// Back to rest where it was first put.
    fn reset(&mut self);

    /// A hash of the body's state, for checking a replay.
    fn hash(&self) -> u64;

    /// What the body supplies that the brain did not ask for.
    fn engineered(&self) -> Vec<String>;

    /// Where each part of a body that has parts is, for drawing it: the root
    /// and then each link in the order of the body's description, each as a
    /// place in the world (x, y, z) and a turn (a unit quaternion, scalar
    /// first). A body that says nothing is drawn standing at the place and
    /// heading of its state.
    ///
    /// The reduced body has no parts. What it gives is a picture of its gait
    /// stand-in on the jointed body's legs (`sim/stepping.rs`), which nothing
    /// but a view reads.
    fn poses(&self, _out: &mut Vec<[f64; 7]>) {}
}

/// Where the body's channels are among the sensor and actuator values.
#[derive(Debug, Clone)]
struct Slots {
    walk_forward: usize,
    walk_turn: usize,
    walk_halt: usize,
    walk_sideways: usize,
    jump: usize,
    takeoff: usize,
    land: usize,
    wing_amplitude: [usize; 2],
    flight_yaw: usize,
    flight_pitch: usize,
    flight_roll: usize,
    proboscis_extend: usize,
    ingest: usize,
    groom: [usize; 5],
    wing_extend: [usize; 2],
    song: [usize; 2],
    foreleg_reach: [usize; 2],
    abdomen_bend: usize,
    copulate: usize,
    wing_threat: usize,
    lunge: usize,
    leg_kick: usize,
    head: [usize; 3],
    antenna: [usize; 2],
    // Sensors.
    leg_contact: [usize; 6],
    leg_load: [usize; 6],
    leg_phase: [usize; 6],
    wing_state: usize,
    angular_velocity: [usize; 3],
    linear_acceleration: [usize; 3],
    gravity_direction: [usize; 3],
    airspeed: usize,
    energy: usize,
    water: usize,
    crop_fill: usize,
    walk_drive: usize,
}

impl Slots {
    fn new(layout: &Layout) -> Self {
        let slot = |channel: &str, element: &str| {
            layout
                .slot(channel, element)
                .unwrap_or_else(|| panic!("the channel list has no {channel}.{element}"))
        };
        let pair = |channel: &str| [slot(channel, "left"), slot(channel, "right")];
        let legs = |channel: &str| LEGS.map(|leg| slot(channel, leg));
        let axes = |channel: &str| ["x", "y", "z"].map(|axis| slot(channel, axis));
        Self {
            walk_forward: slot("walk_forward", ""),
            walk_turn: slot("walk_turn", ""),
            walk_halt: slot("walk_halt", ""),
            walk_sideways: slot("walk_sideways", ""),
            jump: slot("jump", ""),
            takeoff: slot("takeoff", ""),
            land: slot("land", ""),
            wing_amplitude: pair("wing_amplitude"),
            flight_yaw: slot("flight_yaw", ""),
            flight_pitch: slot("flight_pitch", ""),
            flight_roll: slot("flight_roll", ""),
            proboscis_extend: slot("proboscis_extend", ""),
            ingest: slot("ingest", ""),
            groom: GROOMED.map(|part| slot("groom", part)),
            wing_extend: pair("wing_extend"),
            song: [slot("song", "pulse"), slot("song", "sine")],
            foreleg_reach: pair("foreleg_reach"),
            abdomen_bend: slot("abdomen_bend", ""),
            copulate: slot("copulate", ""),
            wing_threat: slot("wing_threat", ""),
            lunge: slot("lunge", ""),
            leg_kick: slot("leg_kick", ""),
            head: ["yaw", "pitch", "roll"].map(|axis| slot("head", axis)),
            antenna: pair("antenna"),
            leg_contact: legs("leg_contact"),
            leg_load: legs("leg_load"),
            leg_phase: legs("leg_phase"),
            wing_state: slot("wing_state", ""),
            angular_velocity: axes("angular_velocity"),
            linear_acceleration: axes("linear_acceleration"),
            gravity_direction: axes("gravity_direction"),
            airspeed: slot("airspeed", ""),
            energy: slot("energy", ""),
            water: slot("water", ""),
            crop_fill: slot("crop_fill", ""),
            walk_drive: slot("walk_drive", ""),
        }
    }
}

/// The reduced-order body. See the module's documentation.
#[derive(Debug, Clone)]
pub struct ReducedBody {
    pub shape: Shape,
    pub parts: Parts,
    pub(super) state: State,
    start: ([f64; 3], f64),
    slots: Slots,
    sensor_count: usize,
    actuator_count: usize,
}

/// Moves `value` towards `target` over `lag` seconds, by one step.
fn follow(value: f64, target: f64, lag: f64) -> f64 {
    value + (target - value) * (STEP / lag).min(1.0)
}

impl ReducedBody {
    /// A body at rest at a position, facing along `yaw`.
    pub fn new(layout: &Layout, position: [f64; 3], yaw: f64) -> Self {
        Self {
            shape: Shape::default(),
            parts: Parts::default(),
            state: State::rest(position, yaw),
            start: (position, yaw),
            slots: Slots::new(layout),
            sensor_count: layout.sensor_count(),
            actuator_count: layout.actuator_count(),
        }
    }

    /// The same body with other engineered parts.
    pub fn with_parts(mut self, parts: Parts) -> Self {
        self.parts = parts;
        self
    }

    /// The time a leg spends on the ground in each step at a walking speed: the
    /// power law DeAngelis et al. 2019 fitted, 932.8 ms times the speed in mm/s to
    /// the power -1.025. Theirs are females at 34 degrees, and their stance is a leg
    /// moving slower than 20 mm/s, not a foot on the ground
    /// (decision D001 in `vault/decision/`).
    pub fn stance(&self, speed: f64) -> f64 {
        0.9328 * speed.max(self.shape.stand_below).powf(-1.025)
    }

    /// Steps per second of one leg at a walking speed. Zero when standing.
    pub fn step_frequency(&self, speed: f64) -> f64 {
        if speed < self.shape.stand_below {
            0.0
        } else {
            1.0 / (self.stance(speed) + self.shape.swing)
        }
    }

    /// If the gait stand-in is stepping the legs: the time a foot is down in
    /// a step, seconds, and the share of the step's cycle that is.
    pub fn stepping(&self) -> Option<(f64, f64)> {
        let state = &self.state;
        let pace = state.speed.hypot(state.side_speed);
        (self.parts.gait && state.mode != Mode::Airborne && pace >= self.shape.stand_below).then(
            || {
                let stance = self.stance(pace);
                (stance, stance / (stance + self.shape.swing))
            },
        )
    }

    fn events(&mut self, actuators: &[f64]) {
        let fired = |slot: usize| actuators[slot] > 0.5;
        let state = &mut self.state;
        let shape = &self.shape;
        if state.mode == Mode::Ground {
            if fired(self.slots.jump) {
                // Nothing read from the brain gives a jump its direction
                // (`findings.md`, entry 7; open question Q008), so it goes the
                // way the body faces. The supplied behaviour, when switched
                // on, sends it to the side the fly is turning to.
                let turn = if self.parts.jump_steering {
                    actuators[self.slots.walk_turn].clamp(-1.0, 1.0)
                } else {
                    0.0
                };
                state.mode = Mode::Launching {
                    remaining: shape.jump_push,
                    speed: shape.jump_speed,
                    elevation: shape.jump_elevation,
                    azimuth: state.yaw + turn * std::f64::consts::FRAC_PI_2,
                };
                state.jumps += 1;
            } else if fired(self.slots.takeoff) {
                state.mode = Mode::Launching {
                    remaining: shape.takeoff_push,
                    speed: shape.takeoff_speed,
                    elevation: shape.takeoff_elevation,
                    azimuth: state.yaw,
                };
                state.takeoffs += 1;
            }
            if fired(self.slots.lunge) {
                // A lunge is a dash at twice top walking speed that the walking
                // lag then brings back down.
                state.speed = 2.0 * shape.walk_speed;
                state.lunges += 1;
            }
        } else if state.mode == Mode::Airborne && fired(self.slots.land) {
            state.landing = true;
        }
        if fired(self.slots.leg_kick) {
            state.kicks += 1;
        }
    }

    pub(super) fn postures(&mut self, actuators: &[f64]) {
        let lag = self.shape.posture_lag;
        let slots = &self.slots;
        let state = &mut self.state;
        let level = |slot: usize| actuators[slot].clamp(0.0, 1.0);
        let signed = |slot: usize| actuators[slot].clamp(-1.0, 1.0);
        state.proboscis = follow(state.proboscis, level(slots.proboscis_extend), lag);
        state.ingest = follow(state.ingest, level(slots.ingest), lag);
        for (value, &slot) in state.groom.iter_mut().zip(&slots.groom) {
            *value = follow(*value, level(slot), lag);
        }
        for side in 0..2 {
            state.wing_extend[side] =
                follow(state.wing_extend[side], level(slots.wing_extend[side]), lag);
            state.song[side] = follow(state.song[side], level(slots.song[side]), lag);
            state.foreleg_reach[side] = follow(
                state.foreleg_reach[side],
                level(slots.foreleg_reach[side]),
                lag,
            );
            state.antenna[side] = follow(state.antenna[side], signed(slots.antenna[side]), lag);
        }
        state.abdomen_bend = follow(state.abdomen_bend, signed(slots.abdomen_bend), lag);
        state.copulate = follow(state.copulate, level(slots.copulate), lag);
        state.wing_threat = follow(state.wing_threat, level(slots.wing_threat), lag);
        for axis in 0..3 {
            state.head[axis] = follow(state.head[axis], signed(slots.head[axis]), lag);
        }
    }

    /// One step on the ground. Returns which legs are down.
    fn walk(&mut self, actuators: &[f64], ground: &dyn Ground, pushing: bool) -> [bool; 6] {
        let shape = self.shape;
        let slots = &self.slots;
        let state = &mut self.state;
        // A fly that is pushing off does not walk.
        let brake = if pushing {
            0.0
        } else {
            1.0 - actuators[slots.walk_halt].clamp(0.0, 1.0)
        };
        let forward = actuators[slots.walk_forward].clamp(-1.0, 1.0);
        let reach = if forward >= 0.0 { 1.0 } else { shape.backward };
        let wanted = shape.walk_speed * reach * forward * brake;
        let sideways = actuators[slots.walk_sideways].clamp(-1.0, 1.0);
        let wanted_side = shape.walk_speed * shape.sideways * sideways * brake;
        let wanted_turn = shape.turn_rate * actuators[slots.walk_turn].clamp(-1.0, 1.0) * brake;
        state.speed = follow(state.speed, wanted, shape.speed_lag);
        state.side_speed = follow(state.side_speed, wanted_side, shape.speed_lag);
        state.yaw_rate = follow(state.yaw_rate, wanted_turn, shape.turn_lag);
        state.yaw += state.yaw_rate * STEP;

        let [cos, sin] = state.heading();
        state.velocity = [
            state.speed * cos - state.side_speed * sin,
            state.speed * sin + state.side_speed * cos,
            0.0,
        ];
        state.position[0] += state.velocity[0] * STEP;
        state.position[1] += state.velocity[1] * STEP;
        state.position[2] = ground.height(state.position[0], state.position[1]);
        state.pitch = 0.0;
        state.roll = 0.0;
        state.pitch_rate = 0.0;
        state.roll_rate = 0.0;
        state.felt = [0.0, 0.0, GRAVITY];

        let pace = state.speed.hypot(state.side_speed);
        if !self.parts.gait || pace < shape.stand_below {
            return [true; 6];
        }
        let stance = 0.9328 * pace.powf(-1.025);
        let period = stance + shape.swing;
        state.leg_phase = (state.leg_phase + STEP / period).fract();
        let duty = stance / period;
        TRIPOD.map(|offset| (state.leg_phase + offset).fract() < duty)
    }

    /// One step in the air. Returns the lift produced (in body weights), for
    /// energy accounting.
    fn fly(&mut self, actuators: &[f64], ground: &dyn Ground) -> f64 {
        let shape = self.shape;
        let parts = self.parts;
        let slots = &self.slots;
        let state = &mut self.state;
        state.flight_time += STEP;
        if parts
            .flight_seconds
            .is_some_and(|limit| state.flight_time >= limit)
        {
            state.landing = true;
        }

        // Wing amplitude per side; 1 carries a level body. The hover part asks
        // for what carries the body at its present tilt, since a tilted body
        // spends some of its lift on moving sideways.
        let carrying = (1.0 / (state.pitch.cos() * state.roll.cos()).max(0.2))
            .min(shape.max_lift)
            .sqrt();
        let amplitude = |slot: usize| {
            let commanded = actuators[slot].clamp(0.0, 1.8);
            if state.landing {
                shape.landing_amplitude
            } else if parts.hover && commanded == 0.0 {
                carrying
            } else {
                commanded
            }
        };
        let (left, right) = (
            amplitude(slots.wing_amplitude[0]),
            amplitude(slots.wing_amplitude[1]),
        );
        let lift = ((left * left + right * right) / 2.0).min(shape.max_lift);

        // Attitude. Coming down, the body is held level.
        let command = |slot: usize| {
            if state.landing {
                0.0
            } else {
                actuators[slot].clamp(-1.0, 1.0)
            }
        };
        let (pitch, roll) = (command(slots.flight_pitch), command(slots.flight_roll));
        if parts.stabiliser {
            let stiff = shape.stabiliser_rate;
            let hold = |angle: f64, rate: f64, target: f64| {
                stiff * stiff * (target - angle) - 2.0 * stiff * rate
            };
            state.pitch_rate +=
                hold(state.pitch, state.pitch_rate, shape.tilt_limit * pitch) * STEP;
            state.roll_rate += hold(state.roll, state.roll_rate, shape.tilt_limit * roll) * STEP;
        } else {
            state.pitch_rate = shape.stabiliser_rate * pitch;
            state.roll_rate = shape.stabiliser_rate * roll;
        }
        state.pitch += state.pitch_rate * STEP;
        state.roll += state.roll_rate * STEP;
        // The right wing beating harder than the left turns the body left.
        let wanted_turn = shape.flight_turn_rate
            * (command(slots.flight_yaw) + (right * right - left * left)).clamp(-1.0, 1.0);
        state.yaw_rate = follow(state.yaw_rate, wanted_turn, shape.posture_lag);
        state.yaw += state.yaw_rate * STEP;

        // The wings push along the body's own "up", which pitch tips forwards
        // and roll tips to the left.
        let [cos, sin] = state.heading();
        let along = state.pitch.sin() * state.roll.cos();
        let across = state.roll.sin();
        let up = state.pitch.cos() * state.roll.cos();
        let thrust = GRAVITY * lift;
        let push = [
            thrust * (along * cos - across * sin),
            thrust * (along * sin + across * cos),
            thrust * up,
        ];
        let mut felt = [0.0; 3];
        for axis in 0..3 {
            let weight = if axis == 2 { GRAVITY } else { 0.0 };
            let acceleration = push[axis] - weight - shape.drag * state.velocity[axis];
            state.velocity[axis] += acceleration * STEP;
            state.position[axis] += state.velocity[axis] * STEP;
            felt[axis] = acceleration + weight;
        }
        // What the body feels, in its own frame: along, to the left, and up.
        let axes = rotation(state.yaw, state.pitch, state.roll);
        state.felt = crate::sim::eye::to_head(&axes, felt);
        state.speed = state.velocity[0] * cos + state.velocity[1] * sin;
        state.side_speed = -state.velocity[0] * sin + state.velocity[1] * cos;

        let floor = ground.height(state.position[0], state.position[1]);
        if state.position[2] <= floor && state.velocity[2] <= 0.0 {
            // Down. The body keeps the speed it had along the ground, up to what
            // it can walk at, and the walking lag takes it from there.
            state.position[2] = floor;
            state.mode = Mode::Ground;
            state.landing = false;
            state.flight_time = 0.0;
            state.landings += 1;
            state.speed = state.speed.clamp(-shape.walk_speed, shape.walk_speed);
            state.side_speed = 0.0;
            state.velocity[2] = 0.0;
            state.pitch = 0.0;
            state.roll = 0.0;
            state.pitch_rate = 0.0;
            state.roll_rate = 0.0;
        }
        lift
    }

    pub(super) fn spend(&mut self, lift: f64) {
        if !self.parts.energy {
            return;
        }
        let shape = &self.shape;
        let state = &mut self.state;
        let moving = state.speed.hypot(state.side_speed) / shape.walk_speed;
        let cost = match state.mode {
            Mode::Airborne => shape.rest_cost + shape.flight_cost * lift,
            _ => shape.rest_cost + shape.walk_cost * moving.min(2.0),
        };
        state.energy = (state.energy - cost * STEP).max(0.0);
    }
}

impl Body for ReducedBody {
    fn act(&mut self, actuators: &[f64], ms: f64, ground: &dyn Ground) {
        assert_eq!(
            actuators.len(),
            self.actuator_count,
            "one value per element of every actuator channel"
        );
        self.events(actuators);
        let steps = (ms / 1000.0 / STEP).round().max(1.0) as u32;
        let mut down = [0.0; 6];
        let mut carried = [0.0; 6];
        for _ in 0..steps {
            self.postures(actuators);
            let lift = match self.state.mode {
                Mode::Ground => {
                    let legs = self.walk(actuators, ground, false);
                    share(&legs, &mut down, &mut carried);
                    0.0
                }
                Mode::Launching {
                    remaining,
                    speed,
                    elevation,
                    azimuth,
                } => {
                    let legs = self.walk(actuators, ground, true);
                    share(&legs, &mut down, &mut carried);
                    let remaining = remaining - STEP;
                    if remaining > 0.0 {
                        self.state.mode = Mode::Launching {
                            remaining,
                            speed,
                            elevation,
                            azimuth,
                        };
                    } else {
                        let level = speed * elevation.cos();
                        self.state.velocity = [
                            level * azimuth.cos(),
                            level * azimuth.sin(),
                            speed * elevation.sin(),
                        ];
                        self.state.mode = Mode::Airborne;
                        self.state.flight_time = 0.0;
                        self.state.landing = false;
                    }
                    0.0
                }
                Mode::Airborne => self.fly(actuators, ground),
            };
            self.spend(lift);
            self.state.time += STEP;
        }
        let steps = f64::from(steps);
        self.state.contact = down.map(|time| time / steps);
        self.state.load = carried.map(|weight| weight / steps);
    }

    fn sense(&self, sensors: &mut [f64]) {
        assert_eq!(
            sensors.len(),
            self.sensor_count,
            "one value per element of every sensor channel"
        );
        let slots = &self.slots;
        let state = &self.state;
        let walking = self.parts.gait
            && state.mode == Mode::Ground
            && state.speed.hypot(state.side_speed) >= self.shape.stand_below;
        for leg in 0..6 {
            sensors[slots.leg_contact[leg]] = state.contact[leg];
            sensors[slots.leg_load[leg]] = state.load[leg];
            sensors[slots.leg_phase[leg]] = if walking {
                (state.leg_phase + TRIPOD[leg]).fract()
            } else {
                0.0
            };
        }
        sensors[slots.wing_state] = f64::from(u8::from(state.airborne()));
        // About the body's own axes (right-hand rule): along (-roll_rate, since
        // positive roll puts the left side down), to the left (pitch_rate), up (yaw_rate).
        let rates = [-state.roll_rate, state.pitch_rate, state.yaw_rate];
        // Gravity as the body sees it: to_head(rotation(yaw, pitch, roll), [0, 0, -1]).
        let down = [
            state.pitch.sin(),
            state.pitch.cos() * state.roll.sin(),
            -state.pitch.cos() * state.roll.cos(),
        ];
        for axis in 0..3 {
            sensors[slots.angular_velocity[axis]] = rates[axis];
            // The channel is in m/s^2.
            sensors[slots.linear_acceleration[axis]] = state.felt[axis] / 1000.0;
            sensors[slots.gravity_direction[axis]] = down[axis];
        }
        let [vx, vy, vz] = state.velocity;
        sensors[slots.airspeed] = (vx * vx + vy * vy + vz * vz).sqrt() / 1000.0;
        sensors[slots.energy] = state.energy;
        sensors[slots.water] = state.water;
        sensors[slots.crop_fill] = state.crop;
        if let Some(urge) = self.parts.walk_urge {
            sensors[slots.walk_drive] = urge;
        }
    }

    fn state(&self) -> &State {
        &self.state
    }

    fn state_mut(&mut self) -> &mut State {
        &mut self.state
    }

    fn anatomy(&self) -> Anatomy {
        let state = &self.state;
        let frame = &self.shape.frame;
        let rotation = rotation(state.yaw, state.pitch, state.roll);
        let at = |point: Vector| add(state.position, to_world(&rotation, point));
        let side = |point: Vector| [at(point), at([point[0], -point[1], point[2]])];
        let [left_front, right_front] = side(frame.front_foot);
        let [left_middle, right_middle] = side(frame.middle_foot);
        let [left_hind, right_hind] = side(frame.hind_foot);
        // The proboscis swings forwards and down as it comes out, and stops at
        // whatever the body stands on.
        let mut mouth = at(add(frame.mouth, scale(frame.proboscis, state.proboscis)));
        if state.mode != Mode::Airborne {
            mouth[2] = mouth[2].max(state.position[2]);
        }
        let [forward, left, up] = rotation;
        Anatomy {
            centre: at([0.0, 0.0, frame.height]),
            radius: frame.radius,
            rotation,
            velocity: state.velocity,
            spin: add(
                add(scale(up, state.yaw_rate), scale(left, state.pitch_rate)),
                scale(forward, -state.roll_rate),
            ),
            eyes: side(frame.eye),
            antennae: side(frame.antenna),
            feet: [
                left_front,
                left_middle,
                left_hind,
                right_front,
                right_middle,
                right_hind,
            ],
            feet_down: state.contact,
            mouth,
        }
    }

    fn reset(&mut self) {
        self.state = State::rest(self.start.0, self.start.1);
    }

    fn hash(&self) -> u64 {
        let state = &self.state;
        let mut hasher = StateHasher::new();
        let mut number = |value: f64| hasher.word(value.to_bits());
        number(state.time);
        for value in state.position.iter().chain(&state.velocity) {
            number(*value);
        }
        for value in [
            state.yaw,
            state.pitch,
            state.roll,
            state.yaw_rate,
            state.pitch_rate,
            state.roll_rate,
            state.speed,
            state.side_speed,
            state.leg_phase,
            state.flight_time,
            state.proboscis,
            state.ingest,
            state.abdomen_bend,
            state.copulate,
            state.wing_threat,
            state.energy,
            state.water,
            state.crop,
        ] {
            number(value);
        }
        let lists: [&[f64]; 9] = [
            &state.contact,
            &state.load,
            &state.felt,
            &state.groom,
            &state.wing_extend,
            &state.song,
            &state.foreleg_reach,
            &state.head,
            &state.antenna,
        ];
        for value in lists.into_iter().flatten() {
            number(*value);
        }
        match state.mode {
            Mode::Ground => number(0.0),
            Mode::Airborne => number(1.0),
            Mode::Launching {
                remaining,
                speed,
                elevation,
                azimuth,
            } => {
                for value in [2.0, remaining, speed, elevation, azimuth] {
                    number(value);
                }
            }
        }
        number(f64::from(u8::from(state.landing)));
        for count in [
            state.jumps,
            state.takeoffs,
            state.landings,
            state.lunges,
            state.kicks,
        ] {
            number(f64::from(count));
        }
        hasher.finish()
    }

    fn engineered(&self) -> Vec<String> {
        self.parts.declared()
    }

    fn poses(&self, out: &mut Vec<[f64; 7]>) {
        super::stepping::poses(&self.state, self.stepping(), out);
    }
}

/// Adds one step to each leg's time on the ground and to the weight it carried:
/// the legs that are down share the body's weight equally.
fn share(legs: &[bool; 6], down: &mut [f64; 6], carried: &mut [f64; 6]) {
    let count = legs.iter().filter(|&&leg| leg).count();
    for leg in 0..6 {
        if legs[leg] {
            down[leg] += 1.0;
            carried[leg] += 1.0 / count as f64;
        }
    }
}

/// Which body a fly has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyKind {
    /// The reduced body: commands such as "walk forwards", carried out by
    /// rule.
    #[default]
    Reduced,
    /// The body with jointed legs, moved by physics ([`super::JointedBody`]).
    Jointed,
}

impl BodyKind {
    pub fn is_reduced(&self) -> bool {
        *self == Self::Reduced
    }
}

/// A fly's body: one or the other. What a scenario puts a fly in.
#[derive(Debug, Clone)]
pub enum FlyBody {
    Reduced(Box<ReducedBody>),
    Jointed(Box<super::JointedBody>),
}

impl FlyBody {
    /// A body of a kind, standing at a position and facing along `yaw`.
    pub fn new(kind: BodyKind, layout: &Layout, position: [f64; 3], yaw: f64) -> Self {
        match kind {
            BodyKind::Reduced => Self::Reduced(Box::new(ReducedBody::new(layout, position, yaw))),
            BodyKind::Jointed => {
                Self::Jointed(Box::new(super::JointedBody::new(layout, position, yaw)))
            }
        }
    }

    pub fn kind(&self) -> BodyKind {
        match self {
            Self::Reduced(_) => BodyKind::Reduced,
            Self::Jointed(_) => BodyKind::Jointed,
        }
    }

    /// The parts that can be switched.
    pub fn parts(&self) -> &Parts {
        match self {
            Self::Reduced(body) => &body.parts,
            Self::Jointed(body) => body.parts(),
        }
    }

    pub fn parts_mut(&mut self) -> &mut Parts {
        match self {
            Self::Reduced(body) => &mut body.parts,
            Self::Jointed(body) => body.parts_mut(),
        }
    }

    /// The names of the parts that act on this body when they are switched.
    /// The jointed body keeps the reduced body's switches and uses two.
    pub fn switched(&self) -> &'static [&'static str] {
        match self {
            Self::Reduced(_) => &Parts::NAMES,
            Self::Jointed(_) => &super::JointedBody::SWITCHED,
        }
    }

    /// What stands in for a part of the fly in this body whenever it is
    /// used, with no switch: a name and what it is.
    pub fn fixed(&self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Reduced(_) => &[],
            Self::Jointed(_) => &super::JointedBody::STAND_INS,
        }
    }

    fn inner(&self) -> &dyn Body {
        match self {
            Self::Reduced(body) => body.as_ref(),
            Self::Jointed(body) => body.as_ref(),
        }
    }

    fn inner_mut(&mut self) -> &mut dyn Body {
        match self {
            Self::Reduced(body) => body.as_mut(),
            Self::Jointed(body) => body.as_mut(),
        }
    }
}

impl Body for FlyBody {
    fn act(&mut self, actuators: &[f64], ms: f64, ground: &dyn Ground) {
        self.inner_mut().act(actuators, ms, ground);
    }

    fn sense(&self, sensors: &mut [f64]) {
        self.inner().sense(sensors);
    }

    fn state(&self) -> &State {
        self.inner().state()
    }

    fn state_mut(&mut self) -> &mut State {
        self.inner_mut().state_mut()
    }

    fn anatomy(&self) -> Anatomy {
        self.inner().anatomy()
    }

    fn reset(&mut self) {
        self.inner_mut().reset();
    }

    fn hash(&self) -> u64 {
        self.inner().hash()
    }

    fn engineered(&self) -> Vec<String> {
        self.inner().engineered()
    }

    fn poses(&self, out: &mut Vec<[f64; 7]>) {
        self.inner().poses(out);
    }
}
