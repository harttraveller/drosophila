//! The world a body is in: an arena, light, air, and things.
//!
//! The world is plain shapes. It answers three questions about a body: what its
//! senses receive ([`World::sense`]), where it cannot go ([`World::hold`]) and
//! what it takes in when it feeds ([`World::feed`]). Things move in straight
//! lines at their own velocity; nothing is pushed and nothing has momentum
//! (`vault/plan/backlog.md`, "Dynamics of pushed objects").
//!
//! Units are millimetres and seconds. The floor is the plane z = 0 and the
//! arena is a circle on it, centred on the origin, with a wall round it.
//!
//! What is hand-set here, with no source read: how an odour thins with distance
//! (an exponential over each thing's `reach`), how fast a fly takes food in and
//! how much its crop holds, how wind bends an antenna, and how loud a song is at
//! a distance. They are listed in open question Q021.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

use super::SimError;
use super::body::{Anatomy, Body, Ground, Mode};
use super::eye::{
    Blob, Eyes, Hit, Pose, Scene, Vector, View, add, dot, length, scale, sub, to_head,
};
use crate::harness::channels::{HEX, ommatidium};
use crate::harness::{Direction, Layout};
use crate::kernel::hash::StateHasher;

/// How close two surfaces must be to count as touching, mm.
const TOUCHING: f64 = 0.05;
/// How fast a fly takes food in at a full pump rate, microlitres per second.
/// Hand-set.
pub const INTAKE: f64 = 0.1;
/// How much a crop holds, microlitres. Hand-set.
pub const CROP: f64 = 1.0;
/// The distance at which a song is heard at half its strength, mm. Hand-set.
const SONG_REACH: f64 = 40.0;
/// The wind that bends an antenna as far as it goes, mm/s. Hand-set.
const FULL_WIND: f64 = 1000.0;

const LEGS: [&str; 6] = ["LF", "LM", "LH", "RF", "RM", "RH"];
const SIDES: [&str; 2] = ["left", "right"];

/// What the wall of the arena looks like.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Pattern {
    /// One even shade. An eye sees no motion on it.
    Plain { luminance: f64 },
    /// Upright stripes, dark and bright in turn, `pairs` of them round the
    /// wall. The pattern turns about the arena's centre at `turn_rate` rad/s,
    /// anticlockwise from above when positive: the drum of an optomotor
    /// experiment.
    Stripes {
        pairs: u32,
        dark: f64,
        bright: f64,
        #[serde(default)]
        turn_rate: f64,
    },
}

impl Pattern {
    /// The shade at an angle round the wall at a time, and whether it has a
    /// pattern.
    fn at(&self, angle: f64, time: f64) -> (f64, bool) {
        match *self {
            Self::Plain { luminance } => (luminance, false),
            Self::Stripes {
                pairs,
                dark,
                bright,
                turn_rate,
            } => {
                let along = (angle - turn_rate * time) * f64::from(pairs) / PI;
                let stripe = along.floor() as i64;
                (
                    if stripe.rem_euclid(2) == 0 {
                        dark
                    } else {
                        bright
                    },
                    true,
                )
            }
        }
    }

    /// How fast the pattern turns, rad/s.
    pub fn turn_rate(&self) -> f64 {
        match *self {
            Self::Plain { .. } => 0.0,
            Self::Stripes { turn_rate, .. } => turn_rate,
        }
    }
}

/// The arena: a round floor with a wall.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Arena {
    pub radius: f64,
    pub wall_height: f64,
    pub wall: Pattern,
    /// The shade of the floor, and whether it has a grain an eye sees moving.
    pub floor: f64,
    pub floor_textured: bool,
}

impl Default for Arena {
    fn default() -> Self {
        Self {
            radius: 50.0,
            wall_height: 20.0,
            wall: Pattern::Plain { luminance: 0.5 },
            floor: 0.5,
            floor_textured: true,
        }
    }
}

/// The light: a level that reaches every surface, and a source in one
/// direction that reaches the surfaces that face it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Light {
    pub ambient: f64,
    pub sun: f64,
    /// The way the sun's light travels. Straight down by default.
    pub direction: Vector,
    /// The radiance of the sky: what an eye receives where it sees no surface.
    pub sky: f64,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            ambient: 0.5,
            sun: 0.5,
            direction: [0.0, 0.0, -1.0],
            sky: 1.0,
        }
    }
}

impl Light {
    /// The radiance that comes off a surface of a shade, facing along `normal`.
    fn on(&self, shade: f64, normal: Vector) -> f64 {
        let reach = length(self.direction);
        let facing = if reach > 0.0 {
            (-dot(normal, self.direction) / reach).max(0.0)
        } else {
            0.0
        };
        (shade * (self.ambient + self.sun * facing)).clamp(0.0, 1.0)
    }
}

/// The air.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Air {
    /// The wind, mm/s.
    pub wind: Vector,
    /// Degrees C.
    pub temperature: f64,
    /// Relative humidity, 0 to 1.
    pub humidity: f64,
    /// The fraction of the day that has passed.
    pub time_of_day: f64,
}

impl Default for Air {
    fn default() -> Self {
        Self {
            wind: [0.0; 3],
            temperature: 25.0,
            humidity: 0.5,
            time_of_day: 0.5,
        }
    }
}

/// The shape of a thing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Form {
    /// A ball. Its position is its centre.
    Sphere { radius: f64 },
    /// An upright post. Its position is the middle of its base.
    Cylinder { radius: f64, height: f64 },
    /// A flat round patch on the floor, to walk on. Its position is its middle.
    Patch { radius: f64 },
}

/// One thing in the world: an obstacle, food, a drop held to the fly, something
/// that comes at it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    pub name: String,
    pub form: Form,
    pub position: Vector,
    /// It moves in a straight line at this velocity, mm/s.
    #[serde(default)]
    pub velocity: Vector,
    /// Its shade, 0 black to 1 white.
    #[serde(default = "dark")]
    pub luminance: f64,
    /// A body cannot pass through it, and an eye can see it loom. A patch is
    /// never solid.
    #[serde(default)]
    pub solid: bool,
    /// What it tastes of, each 0 to 1: `sugar`, `bitter`, `water`, `low_salt`,
    /// `high_salt`, `pheromone`.
    #[serde(default)]
    pub taste: BTreeMap<String, f64>,
    /// How much of it there is to eat, microlitres. Without a figure it never
    /// runs out.
    #[serde(default)]
    pub amount: Option<f64>,
    /// What it smells of: the strength at its position, 0 to 1, for each
    /// glomerulus named, or for `co2`.
    #[serde(default)]
    pub odour: BTreeMap<String, f64>,
    /// The distance over which its smell falls to 1/e, mm.
    #[serde(default = "reach")]
    pub reach: f64,
}

fn dark() -> f64 {
    0.2
}

fn reach() -> f64 {
    10.0
}

impl Thing {
    /// Whether a point touches it.
    fn touches(&self, point: Vector) -> bool {
        let offset = sub(point, self.position);
        let level = offset[0].hypot(offset[1]);
        match self.form {
            Form::Sphere { radius } => length(offset) <= radius + TOUCHING,
            Form::Cylinder { radius, height } => {
                level <= radius + TOUCHING && (-TOUCHING..=height + TOUCHING).contains(&offset[2])
            }
            Form::Patch { radius } => level <= radius && offset[2] <= TOUCHING,
        }
    }

    /// Whether there is any of it left to taste.
    fn left(&self) -> bool {
        !self.taste.is_empty() && self.amount.is_none_or(|amount| amount > 0.0)
    }

    /// The sphere that encloses it, if it is something an eye sees as a whole.
    fn blob(&self) -> Option<Blob> {
        if !self.solid {
            return None;
        }
        match self.form {
            Form::Sphere { radius } => Some(Blob {
                centre: self.position,
                radius,
                velocity: self.velocity,
            }),
            Form::Cylinder { radius, height } => Some(Blob {
                centre: add(self.position, [0.0, 0.0, height / 2.0]),
                radius: radius.hypot(height / 2.0),
                velocity: self.velocity,
            }),
            Form::Patch { .. } => None,
        }
    }
}

/// A change to the world between two ticks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    /// Puts a thing in. Its name must be new.
    Add(Thing),
    /// Takes the thing of this name out.
    Remove(String),
    /// Moves a thing, and gives it a new velocity if one is stated.
    Place {
        name: String,
        position: Vector,
        #[serde(default)]
        velocity: Option<Vector>,
    },
}

/// Another fly, as the world shows it to this one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Neighbour {
    pub centre: Vector,
    pub radius: f64,
    pub velocity: Vector,
    /// How strongly it sings: pulse, then sine.
    pub song: [f64; 2],
}

/// A world. See the module's documentation.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct World {
    pub arena: Arena,
    pub light: Light,
    pub air: Air,
    pub things: Vec<Thing>,
    /// Seconds since the world began.
    #[serde(skip)]
    time: f64,
}

/// Where the channels the world fills are among the sensor values.
#[derive(Debug, Clone)]
pub struct Slots {
    luminance: [usize; 2],
    /// Yaw, pitch, roll, forward, side, lift; each left then right.
    flow: [[usize; 2]; 6],
    /// Size, expansion, azimuth, elevation.
    loom: [[usize; 2]; 4],
    /// Azimuth, elevation, size, speed.
    target: [[usize; 2]; 4],
    odour: [BTreeMap<String, usize>; 2],
    labellum: BTreeMap<String, usize>,
    legs: [BTreeMap<String, usize>; 6],
    /// Per side: head, thorax, abdomen.
    touch: [[usize; 3]; 2],
    deflection: [usize; 2],
    /// Per side: pulse, sine.
    sound: [[usize; 2]; 2],
    temperature: [usize; 2],
    humidity: usize,
    time_of_day: usize,
    /// Per side: where its first ommatidium is. The others follow in the order
    /// of their hex coordinates, the first varying slowest.
    ommatidium: [usize; 2],
}

impl Slots {
    pub fn new(layout: &Layout) -> Self {
        let slot = |channel: &str, element: &str| {
            layout
                .slot(channel, element)
                .unwrap_or_else(|| panic!("the channel list has no {channel}.{element}"))
        };
        let pair = |channel: &str| SIDES.map(|side| slot(channel, side));
        // The elements of a channel that begin with a prefix, by what follows.
        let under = |channel: &str, prefix: &str| -> BTreeMap<String, usize> {
            let (_, found) = layout.channel(channel).expect("the channel is in the list");
            assert_eq!(found.direction, Direction::Sensor);
            found
                .elements
                .iter()
                .filter_map(|element| element.strip_prefix(prefix))
                .map(|rest| (rest.to_owned(), slot(channel, &format!("{prefix}{rest}"))))
                .collect()
        };
        let mut odour = SIDES.map(|side| under("odor", &format!("{side}.")));
        for (side, slots) in SIDES.iter().zip(&mut odour) {
            slots.insert("co2".to_owned(), slot("co2", side));
        }
        Self {
            luminance: pair("eye_mean_luminance"),
            flow: [
                "flow_yaw",
                "flow_pitch",
                "flow_roll",
                "flow_forward",
                "flow_side",
                "flow_lift",
            ]
            .map(pair),
            loom: [
                "loom_size",
                "loom_expansion",
                "loom_azimuth",
                "loom_elevation",
            ]
            .map(pair),
            target: [
                "target_azimuth",
                "target_elevation",
                "target_size",
                "target_speed",
            ]
            .map(pair),
            odour,
            labellum: under("taste_labellum", ""),
            legs: LEGS.map(|leg| under("taste_leg", &format!("{leg}."))),
            touch: SIDES.map(|side| {
                ["head", "thorax", "abdomen"]
                    .map(|part| slot("body_touch", &format!("{side}.{part}")))
            }),
            deflection: pair("antenna_deflection"),
            sound: SIDES
                .map(|side| ["pulse", "sine"].map(|band| slot("sound", &format!("{side}.{band}")))),
            temperature: pair("temperature"),
            humidity: slot("humidity", ""),
            time_of_day: slot("time_of_day", ""),
            ommatidium: SIDES
                .map(|side| slot("ommatidium", &format!("{side}.{}", ommatidium(1, 1)))),
        }
    }
}

impl Slots {
    /// Whether the proboscis tastes anything in these sensor values.
    pub fn tastes_at_mouth(&self, values: &[f64]) -> bool {
        self.labellum.values().any(|&slot| values[slot] > 0.0)
    }

    /// Whether any foot tastes anything in these sensor values.
    pub fn tastes_underfoot(&self, values: &[f64]) -> bool {
        self.legs
            .iter()
            .any(|leg| leg.values().any(|&slot| values[slot] > 0.0))
    }
}

/// What an eye looks at: the world, and the other flies in it.
struct Sight<'a> {
    world: &'a World,
    others: &'a [Neighbour],
    /// Per thing: its place among the blobs, if it is one.
    places: Vec<Option<usize>>,
    blobs: Vec<Blob>,
}

impl<'a> Sight<'a> {
    fn new(world: &'a World, others: &'a [Neighbour]) -> Self {
        let mut blobs = Vec::new();
        let places = world
            .things
            .iter()
            .map(|thing| {
                thing.blob().map(|blob| {
                    blobs.push(blob);
                    blobs.len() - 1
                })
            })
            .collect();
        blobs.extend(others.iter().map(|other| Blob {
            centre: other.centre,
            radius: other.radius,
            velocity: other.velocity,
        }));
        Self {
            world,
            others,
            places,
            blobs,
        }
    }
}

/// Keeps the nearer of two hits.
fn nearer(best: &mut Option<Hit>, hit: Hit) {
    if hit.distance > 1e-9 && best.is_none_or(|held| hit.distance < held.distance) {
        *best = Some(hit);
    }
}

/// Where a ray meets a sphere: the distance, and the outward normal there.
fn meet_sphere(
    origin: Vector,
    direction: Vector,
    centre: Vector,
    radius: f64,
) -> Option<(f64, Vector)> {
    let offset = sub(origin, centre);
    let along = dot(offset, direction);
    let root = along * along - (dot(offset, offset) - radius * radius);
    if root < 0.0 {
        return None;
    }
    let root = root.sqrt();
    // From outside, the near side; from inside, the far one.
    let distance = if -along - root > 1e-9 {
        -along - root
    } else {
        -along + root
    };
    if distance <= 1e-9 {
        return None;
    }
    let point = add(origin, scale(direction, distance));
    Some((distance, scale(sub(point, centre), 1.0 / radius)))
}

/// Where a ray meets an upright post, seen from outside it.
fn meet_post(
    origin: Vector,
    direction: Vector,
    base: Vector,
    radius: f64,
    height: f64,
) -> Option<(f64, Vector)> {
    let offset = sub(origin, base);
    let mut best: Option<(f64, Vector)> = None;
    let level = direction[0] * direction[0] + direction[1] * direction[1];
    if level > 1e-12 {
        let along = offset[0] * direction[0] + offset[1] * direction[1];
        let root = along * along
            - level * (offset[0] * offset[0] + offset[1] * offset[1] - radius * radius);
        if root >= 0.0 {
            let distance = (-along - root.sqrt()) / level;
            let rise = offset[2] + distance * direction[2];
            if distance > 1e-9 && (0.0..=height).contains(&rise) {
                let normal = [
                    (offset[0] + distance * direction[0]) / radius,
                    (offset[1] + distance * direction[1]) / radius,
                    0.0,
                ];
                best = Some((distance, normal));
            }
        }
    }
    // The top, from above.
    if direction[2] < -1e-12 && offset[2] > height {
        let distance = (height - offset[2]) / direction[2];
        let across =
            (offset[0] + distance * direction[0]).hypot(offset[1] + distance * direction[1]);
        if across <= radius && best.is_none_or(|(held, _)| distance < held) {
            best = Some((distance, [0.0, 0.0, 1.0]));
        }
    }
    best
}

impl Scene for Sight<'_> {
    fn cast(&self, origin: Vector, direction: Vector) -> Option<Hit> {
        let world = self.world;
        let arena = &world.arena;
        let mut best = None;

        // The floor, and any patch on it.
        if direction[2] < -1e-12 && origin[2] > 0.0 {
            let distance = -origin[2] / direction[2];
            let point = add(origin, scale(direction, distance));
            let shade = world
                .things
                .iter()
                .rev()
                .find(|thing| {
                    matches!(thing.form, Form::Patch { .. })
                        && thing.touches([point[0], point[1], thing.position[2]])
                })
                .map_or(arena.floor, |patch| patch.luminance);
            nearer(
                &mut best,
                Hit {
                    distance,
                    luminance: world.light.on(shade, [0.0, 0.0, 1.0]),
                    velocity: [0.0; 3],
                    textured: arena.floor_textured,
                    blob: None,
                },
            );
        }

        // The wall, from inside.
        let level = direction[0] * direction[0] + direction[1] * direction[1];
        if level > 1e-12 {
            let along = origin[0] * direction[0] + origin[1] * direction[1];
            let root = along * along
                - level
                    * (origin[0] * origin[0] + origin[1] * origin[1] - arena.radius * arena.radius);
            if root >= 0.0 {
                let distance = (-along + root.sqrt()) / level;
                let point = add(origin, scale(direction, distance));
                if distance > 1e-9 && (0.0..=arena.wall_height).contains(&point[2]) {
                    let (shade, textured) = arena.wall.at(point[1].atan2(point[0]), world.time);
                    let turn = arena.wall.turn_rate();
                    let normal = [-point[0] / arena.radius, -point[1] / arena.radius, 0.0];
                    nearer(
                        &mut best,
                        Hit {
                            distance,
                            luminance: world.light.on(shade, normal),
                            velocity: [-turn * point[1], turn * point[0], 0.0],
                            textured,
                            blob: None,
                        },
                    );
                }
            }
        }

        for (thing, place) in world.things.iter().zip(&self.places) {
            let met = match thing.form {
                Form::Sphere { radius } => meet_sphere(origin, direction, thing.position, radius),
                Form::Cylinder { radius, height } => {
                    meet_post(origin, direction, thing.position, radius, height)
                }
                Form::Patch { .. } => None,
            };
            if let Some((distance, normal)) = met {
                nearer(
                    &mut best,
                    Hit {
                        distance,
                        luminance: world.light.on(thing.luminance, normal),
                        velocity: thing.velocity,
                        textured: false,
                        blob: *place,
                    },
                );
            }
        }

        let first = self.blobs.len() - self.others.len();
        for (index, other) in self.others.iter().enumerate() {
            if let Some((distance, normal)) =
                meet_sphere(origin, direction, other.centre, other.radius)
            {
                nearer(
                    &mut best,
                    Hit {
                        distance,
                        luminance: world.light.on(dark(), normal),
                        velocity: other.velocity,
                        textured: false,
                        blob: Some(first + index),
                    },
                );
            }
        }
        best
    }

    fn sky(&self, _direction: Vector) -> f64 {
        self.world.light.sky
    }

    fn blobs(&self) -> Vec<Blob> {
        self.blobs.clone()
    }
}

impl Ground for World {
    fn height(&self, _x: f64, _y: f64) -> f64 {
        0.0
    }
}

impl World {
    /// Seconds since the world began.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// A thing by name.
    pub fn thing(&self, name: &str) -> Option<&Thing> {
        self.things.iter().find(|thing| thing.name == name)
    }

    /// Checks that every taste and smell a thing has is one the channel list
    /// can carry, and that names are not repeated.
    pub fn check(&self, slots: &Slots) -> Result<(), SimError> {
        for (index, thing) in self.things.iter().enumerate() {
            if self.things[..index]
                .iter()
                .any(|other| other.name == thing.name)
            {
                return Err(SimError::World(format!(
                    "two things are called {}",
                    thing.name
                )));
            }
            for taste in thing.taste.keys() {
                if !slots.labellum.contains_key(taste) && !slots.legs[0].contains_key(taste) {
                    return Err(SimError::World(format!(
                        "{}: no taste channel for {taste}",
                        thing.name
                    )));
                }
            }
            for odour in thing.odour.keys() {
                if !slots.odour[0].contains_key(odour) {
                    return Err(SimError::World(format!(
                        "{}: no glomerulus called {odour}",
                        thing.name
                    )));
                }
            }
        }
        Ok(())
    }

    /// Makes one change. Changes are made between ticks.
    pub fn apply(&mut self, edit: &Edit) -> Result<(), SimError> {
        match edit {
            Edit::Add(thing) => {
                if self.thing(&thing.name).is_some() {
                    return Err(SimError::World(format!(
                        "there is already a thing called {}",
                        thing.name
                    )));
                }
                self.things.push(thing.clone());
            }
            Edit::Remove(name) => {
                let before = self.things.len();
                self.things.retain(|thing| &thing.name != name);
                if self.things.len() == before {
                    return Err(SimError::World(format!("no thing called {name}")));
                }
            }
            Edit::Place {
                name,
                position,
                velocity,
            } => {
                let Some(thing) = self.things.iter_mut().find(|thing| &thing.name == name) else {
                    return Err(SimError::World(format!("no thing called {name}")));
                };
                thing.position = *position;
                if let Some(velocity) = velocity {
                    thing.velocity = *velocity;
                }
            }
        }
        Ok(())
    }

    /// Moves the world on: the clock, and every thing along its line.
    pub fn advance(&mut self, seconds: f64) {
        self.time += seconds;
        for thing in &mut self.things {
            thing.position = add(thing.position, scale(thing.velocity, seconds));
        }
    }

    /// Back to time zero. The things stay as they are.
    pub fn rewind(&mut self) {
        self.time = 0.0;
    }

    /// Writes what the world gives a body's senses into the sensor values, and
    /// returns what its eyes see. Values the world does not supply are left as
    /// they are.
    pub fn sense(
        &self,
        anatomy: &Anatomy,
        eyes: &Eyes,
        others: &[Neighbour],
        slots: &Slots,
        out: &mut [f64],
    ) -> View {
        let sight = Sight::new(self, others);
        let view = eyes.look(
            &sight,
            &Pose {
                eyes: anatomy.eyes,
                rotation: anatomy.rotation,
                velocity: anatomy.velocity,
                spin: anatomy.spin,
            },
        );
        for side in 0..2 {
            out[slots.luminance[side]] = view.mean[side];
            // The light on each ommatidium, for the photoreceptors.
            for (&(hex1, hex2), &light) in eyes.hexes(side).iter().zip(&view.light[side]) {
                let within = (usize::from(hex1) - 1) * usize::from(HEX.1) + usize::from(hex2) - 1;
                out[slots.ommatidium[side] + within] = light;
            }
            let flow = view.flow[side];
            for (kind, value) in [
                flow.yaw,
                flow.pitch,
                flow.roll,
                flow.forward,
                flow.side,
                flow.lift,
            ]
            .into_iter()
            .enumerate()
            {
                out[slots.flow[kind][side]] = value;
            }
            let loom = view.loom[side].unwrap_or_default();
            for (kind, value) in [loom.size, loom.expansion, loom.azimuth, loom.elevation]
                .into_iter()
                .enumerate()
            {
                out[slots.loom[kind][side]] = value;
            }
            let target = view.target[side].unwrap_or_default();
            for (kind, value) in [target.azimuth, target.elevation, target.size, target.speed]
                .into_iter()
                .enumerate()
            {
                out[slots.target[kind][side]] = value;
            }

            // Smell: each thing's odour, thinned by the distance to this antenna.
            for slot in slots.odour[side].values() {
                out[*slot] = 0.0;
            }
            for thing in &self.things {
                let thinned =
                    (-length(sub(anatomy.antennae[side], thing.position)) / thing.reach).exp();
                for (name, strength) in &thing.odour {
                    if let Some(&slot) = slots.odour[side].get(name) {
                        out[slot] = (out[slot] + strength * thinned).min(1.0);
                    }
                }
            }

            // Wind on the antennae: the air's own movement only, not what the
            // fly's walking or flying adds.
            let wind = to_head(&anatomy.rotation, self.air.wind);
            let across = if side == 0 { wind[1] } else { -wind[1] };
            out[slots.deflection[side]] = ((-wind[0] - across) / FULL_WIND).clamp(-1.0, 1.0);

            // The songs of the other flies, each fading with distance.
            for band in 0..2 {
                out[slots.sound[side][band]] = others
                    .iter()
                    .map(|other| {
                        let apart = length(sub(other.centre, anatomy.centre)) / SONG_REACH;
                        other.song[band] / (1.0 + apart * apart)
                    })
                    .sum::<f64>()
                    .min(1.0);
            }
            out[slots.temperature[side]] = self.air.temperature;
            for part in 0..3 {
                out[slots.touch[side][part]] = 0.0;
            }
        }
        out[slots.humidity] = self.air.humidity;
        out[slots.time_of_day] = self.air.time_of_day;

        // Taste: at the tip of the proboscis, and at each foot that is down.
        for slot in slots.labellum.values() {
            out[*slot] = 0.0;
        }
        for leg in &slots.legs {
            for slot in leg.values() {
                out[*slot] = 0.0;
            }
        }
        for thing in self.things.iter().filter(|thing| thing.left()) {
            if thing.touches(anatomy.mouth) {
                for (taste, strength) in &thing.taste {
                    if let Some(&slot) = slots.labellum.get(taste) {
                        out[slot] = f64::max(out[slot], *strength);
                    }
                }
            }
            for leg in 0..6 {
                if anatomy.feet_down[leg] > 0.0 && thing.touches(anatomy.feet[leg]) {
                    for (taste, strength) in &thing.taste {
                        if let Some(&slot) = slots.legs[leg].get(taste) {
                            out[slot] = f64::max(out[slot], strength * anatomy.feet_down[leg]);
                        }
                    }
                }
            }
        }

        // Touch: whatever the body is pressed against, by where it is on the body.
        for towards in self.pressing(anatomy, others) {
            let head = to_head(&anatomy.rotation, towards);
            let part = if head[0] > 0.5 {
                0
            } else if head[0] < -0.5 {
                2
            } else {
                1
            };
            if head[1] > -0.2 {
                out[slots.touch[0][part]] = 1.0;
            }
            if head[1] < 0.2 {
                out[slots.touch[1][part]] = 1.0;
            }
        }
        view
    }

    /// The unit directions, from the body's middle, of everything it is pressed
    /// against: the wall, solid things, other flies.
    fn pressing(&self, anatomy: &Anatomy, others: &[Neighbour]) -> Vec<Vector> {
        let centre = anatomy.centre;
        let mut out = Vec::new();
        let from_middle = centre[0].hypot(centre[1]);
        if from_middle >= self.arena.radius - anatomy.radius - TOUCHING && from_middle > 0.0 {
            out.push([centre[0] / from_middle, centre[1] / from_middle, 0.0]);
        }
        let mut near = |at: Vector, apart: f64| {
            let offset = sub(at, centre);
            let distance = length(offset);
            if distance <= apart + TOUCHING && distance > 0.0 {
                out.push(scale(offset, 1.0 / distance));
            }
        };
        for thing in self.things.iter().filter(|thing| thing.solid) {
            match thing.form {
                Form::Sphere { radius } => near(thing.position, radius + anatomy.radius),
                Form::Cylinder { radius, height } => {
                    if centre[2] - anatomy.radius <= thing.position[2] + height
                        && centre[2] + anatomy.radius >= thing.position[2]
                    {
                        // The nearest point of the post's axis at the body's height.
                        near(
                            [thing.position[0], thing.position[1], centre[2]],
                            radius + anatomy.radius,
                        );
                    }
                }
                Form::Patch { .. } => {}
            }
        }
        for other in others {
            near(other.centre, other.radius + anatomy.radius);
        }
        out
    }

    /// Keeps a body inside the arena and out of solid things and other flies,
    /// by moving it the shortest way along the floor. Returns the names of the
    /// moving things that ran into it.
    pub fn hold(&self, body: &mut dyn Body, others: &[Neighbour]) -> Vec<String> {
        let anatomy = body.anatomy();
        let mut centre = anatomy.centre;
        let mut struck = Vec::new();
        let mut moved = [0.0, 0.0];
        let mut push = |centre: &mut Vector, away: [f64; 2], by: f64| {
            let size = away[0].hypot(away[1]);
            // Straight on top of it: any way out will do.
            let way = if size > 1e-9 {
                [away[0] / size, away[1] / size]
            } else {
                [1.0, 0.0]
            };
            centre[0] += way[0] * by;
            centre[1] += way[1] * by;
            moved[0] += way[0] * by;
            moved[1] += way[1] * by;
        };
        for thing in self.things.iter().filter(|thing| thing.solid) {
            let offset = sub(centre, thing.position);
            let level = offset[0].hypot(offset[1]);
            // How far apart along the floor the two must be at this height.
            let needed = match thing.form {
                Form::Sphere { radius } => {
                    let sum = radius + anatomy.radius;
                    (sum * sum - offset[2] * offset[2]).max(0.0).sqrt()
                }
                Form::Cylinder { radius, height } => {
                    if centre[2] - anatomy.radius < thing.position[2] + height
                        && centre[2] + anatomy.radius > thing.position[2]
                    {
                        radius + anatomy.radius
                    } else {
                        0.0
                    }
                }
                Form::Patch { .. } => 0.0,
            };
            if level < needed {
                push(&mut centre, [offset[0], offset[1]], needed - level);
                if length(thing.velocity) > 0.0 {
                    struck.push(thing.name.clone());
                }
            }
        }
        for other in others {
            let offset = sub(centre, other.centre);
            let level = offset[0].hypot(offset[1]);
            let sum = other.radius + anatomy.radius;
            let needed = (sum * sum - offset[2] * offset[2]).max(0.0).sqrt();
            if level < needed {
                push(&mut centre, [offset[0], offset[1]], needed - level);
            }
        }
        let from_middle = centre[0].hypot(centre[1]);
        let limit = (self.arena.radius - anatomy.radius).max(0.0);
        if from_middle > limit {
            let inward = [-centre[0], -centre[1]];
            push(&mut centre, inward, from_middle - limit);
        }
        if moved != [0.0, 0.0] {
            let state = body.state_mut();
            state.position[0] += moved[0];
            state.position[1] += moved[1];
            if state.mode == Mode::Airborne {
                // In the air it loses the speed it had into the obstacle.
                let size = moved[0].hypot(moved[1]);
                let way = [moved[0] / size, moved[1] / size];
                let into = state.velocity[0] * way[0] + state.velocity[1] * way[1];
                if into < 0.0 {
                    state.velocity[0] -= into * way[0];
                    state.velocity[1] -= into * way[1];
                }
            }
        }
        struck
    }

    /// Moves food from whatever the proboscis is in to the body's crop, at the
    /// rate the body pumps. A pump below a hundredth of its full rate moves
    /// nothing. Returns the amount taken, microlitres.
    pub fn feed(&mut self, body: &mut dyn Body, seconds: f64) -> f64 {
        let mouth = body.anatomy().mouth;
        let pump = body.state().ingest.clamp(0.0, 1.0);
        let room = (1.0 - body.state().crop).max(0.0) * CROP;
        if pump < 0.01 || room <= 0.0 {
            return 0.0;
        }
        let Some(food) = self
            .things
            .iter_mut()
            .find(|thing| thing.left() && thing.touches(mouth))
        else {
            return 0.0;
        };
        let mut taken = (pump * INTAKE * seconds).min(room);
        if let Some(amount) = &mut food.amount {
            taken = taken.min(*amount);
            *amount -= taken;
        }
        body.state_mut().crop += taken / CROP;
        taken
    }

    /// A hash of the world's state, for checking a replay.
    pub fn hash(&self) -> u64 {
        let mut hasher = StateHasher::new();
        hasher.word(self.time.to_bits());
        hasher.word(self.things.len() as u64);
        for thing in &self.things {
            for byte in thing.name.bytes() {
                hasher.word(u64::from(byte));
            }
            for value in thing.position.iter().chain(&thing.velocity) {
                hasher.word(value.to_bits());
            }
            hasher.word(thing.amount.map_or(u64::MAX, f64::to_bits));
        }
        hasher.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::body::ReducedBody;

    fn thing(json: &str) -> Thing {
        serde_json::from_str(json).unwrap()
    }

    fn sensed(layout: &Layout, values: &[f64], channel: &str, element: &str) -> f64 {
        values[layout.slot(channel, element).unwrap()]
    }

    struct Bench {
        layout: Layout,
        slots: Slots,
        eyes: Eyes,
        world: World,
    }

    impl Bench {
        fn new(world: &str) -> Self {
            let layout = Layout::new();
            let slots = Slots::new(&layout);
            let world: World = serde_json::from_str(world).unwrap();
            world.check(&slots).unwrap();
            Self {
                layout,
                slots,
                eyes: Eyes::default(),
                world,
            }
        }

        fn body(&self, position: Vector, yaw: f64) -> ReducedBody {
            ReducedBody::new(&self.layout, position, yaw)
        }

        fn sense(&self, body: &ReducedBody) -> Vec<f64> {
            let mut out = vec![0.0; self.layout.sensor_count()];
            self.world
                .sense(&body.anatomy(), &self.eyes, &[], &self.slots, &mut out);
            out
        }

        fn value(&self, body: &ReducedBody, channel: &str, element: &str) -> f64 {
            sensed(&self.layout, &self.sense(body), channel, element)
        }
    }

    #[test]
    fn a_world_is_read_from_json_and_checked() {
        let bench = Bench::new(
            r#"{
                "arena": {"radius": 40.0, "wall": {"stripes": {"pairs": 6, "dark": 0.1, "bright": 0.9}}},
                "things": [
                    {"name": "sugar", "form": {"patch": {"radius": 3.0}}, "position": [10, 0, 0],
                     "taste": {"sugar": 1.0}, "amount": 0.5, "odour": {"DM1": 0.8, "co2": 0.1}},
                    {"name": "post", "form": {"cylinder": {"radius": 2.0, "height": 10.0}},
                     "position": [0, 15, 0], "solid": true}
                ]
            }"#,
        );
        assert_eq!(
            bench.world.arena.wall_height, 20.0,
            "the rest is the default"
        );
        assert_eq!(bench.world.thing("sugar").unwrap().reach, 10.0);
        let again: World =
            serde_json::from_str(&serde_json::to_string(&bench.world).unwrap()).unwrap();
        assert_eq!(again, bench.world);

        let mut bad = bench.world.clone();
        bad.things[0].taste.insert("umami".to_owned(), 1.0);
        assert!(bad.check(&bench.slots).is_err());
        let mut bad = bench.world.clone();
        bad.things[0].odour.insert("XX9".to_owned(), 1.0);
        assert!(bad.check(&bench.slots).is_err());
        let mut bad = bench.world.clone();
        bad.things[1].name = "sugar".to_owned();
        assert!(bad.check(&bench.slots).is_err());
        assert!(serde_json::from_str::<World>(r#"{"arena": {"sides": 4}}"#).is_err());

        // Edits, and a thing that moves.
        let mut world = bench.world.clone();
        let start = world.hash();
        let ball = thing(
            r#"{"name": "ball", "form": {"sphere": {"radius": 2.0}}, "position": [0, 0, 5],
                "velocity": [10, 0, 0], "solid": true}"#,
        );
        world.apply(&Edit::Add(ball.clone())).unwrap();
        assert!(world.apply(&Edit::Add(ball)).is_err(), "the name is taken");
        world.advance(0.5);
        assert_eq!(world.thing("ball").unwrap().position, [5.0, 0.0, 5.0]);
        assert_eq!(world.time(), 0.5);
        let place: Edit = serde_json::from_str(
            r#"{"place": {"name": "ball", "position": [1, 2, 3], "velocity": [0, 0, 0]}}"#,
        )
        .unwrap();
        world.apply(&place).unwrap();
        world.advance(1.0);
        assert_eq!(world.thing("ball").unwrap().position, [1.0, 2.0, 3.0]);
        assert_ne!(world.hash(), start);
        world.apply(&Edit::Remove("ball".to_owned())).unwrap();
        assert!(world.apply(&Edit::Remove("ball".to_owned())).is_err());
    }

    #[test]
    fn food_is_tasted_by_the_feet_on_it_and_by_a_proboscis_that_reaches_it() {
        let bench = Bench::new(
            r#"{"things": [{"name": "sugar", "form": {"patch": {"radius": 1.5}},
                "position": [1.2, 0, 0], "taste": {"sugar": 0.8, "bitter": 0.1}, "amount": 0.02}]}"#,
        );
        let mut world = bench.world.clone();
        let mut body = bench.body([0.0, 0.0, 0.0], 0.0);
        // The front feet are on the patch; the middle and hind feet are not.
        let values = bench.sense(&body);
        let leg = |name: &str| sensed(&bench.layout, &values, "taste_leg", name);
        assert_eq!((leg("LF.sugar"), leg("RF.sugar")), (0.8, 0.8));
        assert_eq!(
            (leg("LF.bitter"), leg("LM.sugar"), leg("LH.sugar")),
            (0.1, 0.0, 0.0)
        );
        // The proboscis is folded away and tastes nothing, and nothing is eaten.
        assert_eq!(bench.value(&body, "taste_labellum", "sugar"), 0.0);
        body.state_mut().ingest = 1.0;
        assert_eq!(world.feed(&mut body, 1.0), 0.0);

        // Out three quarters of the way it reaches the floor, and tastes.
        body.state_mut().proboscis = 0.5;
        assert_eq!(bench.value(&body, "taste_labellum", "sugar"), 0.0);
        body.state_mut().proboscis = 0.8;
        assert_eq!(bench.value(&body, "taste_labellum", "sugar"), 0.8);
        // It takes food in at the pump's rate until the food is gone.
        let taken = world.feed(&mut body, 0.1);
        assert!((taken - 0.1 * INTAKE).abs() < 1e-12);
        assert!((body.state().crop - taken / CROP).abs() < 1e-12);
        assert!(
            (world.feed(&mut body, 10.0) - 0.01).abs() < 1e-12,
            "only what was left"
        );
        assert_eq!(world.thing("sugar").unwrap().amount, Some(0.0));
        assert_eq!(world.feed(&mut body, 1.0), 0.0);
        // Food that is gone has no taste.
        let gone = Bench {
            world,
            ..Bench::new("{}")
        };
        assert_eq!(gone.value(&body, "taste_labellum", "sugar"), 0.0);
        assert_eq!(gone.value(&body, "taste_leg", "LF.sugar"), 0.0);

        // A fly elsewhere tastes nothing.
        let away = bench.body([20.0, 0.0, 0.0], 0.0);
        assert_eq!(bench.value(&away, "taste_leg", "LF.sugar"), 0.0);
    }

    #[test]
    fn a_smell_is_stronger_at_the_nearer_antenna() {
        let bench = Bench::new(
            r#"{"things": [{"name": "fruit", "form": {"patch": {"radius": 1.0}},
                "position": [0, 5, 0], "odour": {"DM1": 1.0, "co2": 0.5}, "reach": 2.0}]}"#,
        );
        let body = bench.body([0.0, 0.0, 0.0], 0.0);
        let values = bench.sense(&body);
        let (left, right) = (
            sensed(&bench.layout, &values, "odor", "left.DM1"),
            sensed(&bench.layout, &values, "odor", "right.DM1"),
        );
        assert!(left > right && right > 0.0, "{left} {right}");
        assert!((sensed(&bench.layout, &values, "co2", "left") - left / 2.0).abs() < 1e-12);
        assert_eq!(sensed(&bench.layout, &values, "odor", "left.DA1"), 0.0);
        // Turned round, the other antenna is nearer.
        let turned = bench.body([0.0, 0.0, 0.0], PI);
        assert!(
            bench.value(&turned, "odor", "right.DM1") > bench.value(&turned, "odor", "left.DM1")
        );
    }

    #[test]
    fn the_eyes_see_the_wall_the_floor_and_what_comes_at_them() {
        let mut bench = Bench::new(
            r#"{"arena": {"radius": 30.0, "wall": {"stripes":
                {"pairs": 8, "dark": 0.0, "bright": 1.0, "turn_rate": 1.0}}}}"#,
        );
        let body = bench.body([0.0, 0.0, 0.0], 0.0);
        // The drum turns to the left: front to back on the left eye, back to
        // front on the right. Less than the drum's full rate, since the floor
        // and the sky do not turn.
        let (left, right) = (
            bench.value(&body, "flow_yaw", "left"),
            bench.value(&body, "flow_yaw", "right"),
        );
        // (Not exactly opposite: the two eyes do not have quite the same
        // ommatidia.)
        assert!(left > 0.05 && (left + right).abs() < 0.01, "{left} {right}");
        assert!(left < 1.0);
        let light = bench.value(&body, "eye_mean_luminance", "left");
        assert!((0.3..0.9).contains(&light), "{light}");
        // The light on single ommatidia: the middle of the left eye looks level
        // at the striped wall and sees a dark stripe or a bright one, in the
        // ambient light; one near the top of the eye sees the sky. Where the eye
        // has no ommatidium the value stays zero.
        let values = bench.sense(&body);
        let one = |element: &str| sensed(&bench.layout, &values, "ommatidium", element);
        assert!(
            [0.0, 0.5].contains(&one("left.18_19")),
            "{}",
            one("left.18_19")
        );
        assert_eq!(one("left.30_30"), 1.0);
        assert_eq!(one("left.01_01"), 0.0);
        let lit = (0..2)
            .map(|side| {
                let base = bench.slots.ommatidium[side];
                values[base..base + 1404]
                    .iter()
                    .filter(|&&value| value > 0.0)
                    .count()
            })
            .collect::<Vec<_>>();
        assert!(lit[0] > 600 && lit[1] > 600, "{lit:?}");
        assert_eq!(bench.value(&body, "loom_size", "left"), 0.0);

        // A ball coming from the left looms on the left eye only, and darkens it.
        bench.world.things.push(thing(
            r#"{"name": "ball", "form": {"sphere": {"radius": 3.0}}, "position": [1, 20, 1],
                "velocity": [0, -50, 0], "solid": true, "luminance": 0.0}"#,
        ));
        let values = bench.sense(&body);
        let get = |channel: &str, side: &str| sensed(&bench.layout, &values, channel, side);
        assert!(get("loom_size", "left") > 0.2 && get("loom_expansion", "left") > 0.3);
        assert!((get("loom_azimuth", "left") - PI / 2.0).abs() < 0.05);
        assert_eq!(get("loom_size", "right"), 0.0);
        assert!(get("eye_mean_luminance", "left") < light);

        // Behind a post it is not seen.
        bench.world.things.push(thing(
            r#"{"name": "post", "form": {"cylinder": {"radius": 4.0, "height": 15.0}},
                "position": [1, 8, 0], "solid": true}"#,
        ));
        assert_eq!(bench.value(&body, "loom_size", "left"), 0.0);
    }

    #[test]
    fn the_wall_and_solid_things_hold_a_body_and_it_feels_them() {
        let mut bench = Bench::new(
            r#"{"arena": {"radius": 20.0}, "things": [
                {"name": "post", "form": {"cylinder": {"radius": 2.0, "height": 10.0}},
                 "position": [10, 0, 0], "solid": true}]}"#,
        );
        // Walked into the post from the west: pushed back to touching, and felt
        // on the head, both sides.
        let mut body = bench.body([7.5, 0.0, 0.0], 0.0);
        assert!(
            bench.world.hold(&mut body, &[]).is_empty(),
            "the post is not moving"
        );
        assert!((body.state().position[0] - 6.75).abs() < 1e-9);
        let values = bench.sense(&body);
        let touch = |element: &str| sensed(&bench.layout, &values, "body_touch", element);
        assert_eq!((touch("left.head"), touch("right.head")), (1.0, 1.0));
        assert_eq!((touch("left.thorax"), touch("left.abdomen")), (0.0, 0.0));

        // Past the wall on the north side: brought back inside, and felt on the
        // left, since the body faces east.
        let mut body = bench.body([0.0, 25.0, 0.0], 0.0);
        bench.world.hold(&mut body, &[]);
        assert!((body.state().position[1] - 18.75).abs() < 1e-9);
        let values = bench.sense(&body);
        let touch = |element: &str| sensed(&bench.layout, &values, "body_touch", element);
        assert_eq!((touch("left.thorax"), touch("right.thorax")), (1.0, 0.0));

        // A ball that moves into a body strikes it, and pushes it aside.
        bench.world.things.push(thing(
            r#"{"name": "ball", "form": {"sphere": {"radius": 2.0}}, "position": [-10, 1, 0.5],
                "velocity": [0, -5, 0], "solid": true}"#,
        ));
        let mut body = bench.body([-10.0, 0.0, 0.0], 0.0);
        assert_eq!(bench.world.hold(&mut body, &[]), ["ball"]);
        assert!((body.state().position[1] + 2.25).abs() < 1e-9);
        // In the open nothing holds or touches it.
        let mut body = bench.body([0.0, 0.0, 0.0], 0.0);
        assert!(bench.world.hold(&mut body, &[]).is_empty());
        assert_eq!(body.state().position, [0.0, 0.0, 0.0]);
        assert_eq!(bench.value(&body, "body_touch", "left.head"), 0.0);
    }
}
