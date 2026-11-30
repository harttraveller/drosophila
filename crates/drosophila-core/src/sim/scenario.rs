//! A scenario: a simulation written down as data, with the scores it reports.
//!
//! A scenario file is JSON. It says what the world holds, where the flies
//! start, which inputs the experimenter applies for the whole run, what is
//! changed in the world and when, and what a clock does when it stands in for
//! the fly as a comparison. Running one gives an [`Outcome`]: every score term
//! on its own, the list of what was engineered, and a [`WorldRecording`] from
//! which the run can be made again and checked.
//!
//! A scenario is seeded. The seed moves the flies' starting places within the
//! scatter the scenario allows; the brain's own seed is the caller's.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::SimError;
use super::body::{Body, BodyKind, FlyBody};
use super::creature::{Beat, Clock, Creature, Mind};
use super::eye::{EyeOptics, Eyes, Vector};
use super::live::{Act, Live};
use super::simulation::{Simulation, Tether};
use super::world::{Edit, Pattern, World};

/// Where a fly starts.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub position: Vector,
    /// The way it faces, rad: 0 is along x, positive is to the left.
    #[serde(default)]
    pub yaw: f64,
    /// The seed moves the start by up to this far along the floor, mm.
    #[serde(default)]
    pub scatter: f64,
    /// The seed turns the start by up to this much either way, rad.
    #[serde(default)]
    pub swing: f64,
}

/// A change to the world at a time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// Seconds from the start. It is made before the first tick at or after
    /// this time.
    pub at: f64,
    pub edit: Edit,
    /// Positions and velocities in the edit are given from the first fly, as
    /// it stands at that moment: x ahead of it, y to its left, z up from where
    /// it stands. For something held to a fly or sent at it.
    #[serde(default)]
    pub by_fly: bool,
}

/// A scenario. See the module's documentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub name: String,
    /// What it is for, in words.
    #[serde(default)]
    pub about: String,
    /// How long it runs, seconds.
    pub seconds: f64,
    #[serde(default)]
    pub world: World,
    /// The body every fly of it has: `reduced`, or `jointed` for the one
    /// with legs moved by physics.
    #[serde(default, skip_serializing_if = "BodyKind::is_reduced")]
    pub body: BodyKind,
    /// Compound-eye optics: uniform 5° sphere (default) or `Zhao 2025` measured
    /// viewing directions, with optional Gaussian acceptance angle.
    #[serde(default, skip_serializing_if = "EyeOptics::is_default")]
    pub optics: EyeOptics,
    pub flies: Vec<Start>,
    /// Sensor values the experimenter holds for the whole run, by name:
    /// `walk_drive`, `taste_labellum.sugar`. Each is listed with the results.
    #[serde(default)]
    pub inputs: BTreeMap<String, f64>,
    /// Sensor channels switched on or off for the brain.
    #[serde(default)]
    pub hear: BTreeMap<String, bool>,
    #[serde(default)]
    pub events: Vec<Event>,
    /// What the clock does when it stands in for the fly: actuator values by
    /// name, each with its beat.
    #[serde(default)]
    pub clock: BTreeMap<String, Beat>,
    /// The seconds between which leaving the ground counts as an answer to
    /// what the scenario sends at the fly.
    #[serde(default)]
    pub window: Option<[f64; 2]>,
    /// How the flies are held: `free`, `pivot` or `fixed`.
    #[serde(default)]
    pub tether: Tether,
    /// On an odd seed the whole scenario is run as its mirror image, left for
    /// right, so that a fly or a clock that favours one side gains nothing
    /// from it over a set of seeds.
    #[serde(default)]
    pub flip: bool,
    /// The score term this scenario is about.
    pub primary: String,
}

/// The tick of a recording that does not say: the one every run had before a
/// recording said.
fn usual_tick() -> f64 {
    20.0
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_usual_tick(tick_ms: &f64) -> bool {
    *tick_ms == usual_tick()
}

/// A run that can be made again: the scenario, the seed, every change made to
/// the world with its tick, and the hash of everything every so many ticks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldRecording {
    pub scenario: Scenario,
    pub seed: u64,
    /// The length of a tick, ms. The minds it is replayed with must have the
    /// same one. A recording that does not say was made at 20 ms.
    #[serde(default = "usual_tick", skip_serializing_if = "is_usual_tick")]
    pub tick_ms: f64,
    pub ticks: u64,
    pub edits: Vec<(u64, Edit)>,
    /// What else was done by hand, each with the number of the tick it came
    /// before: inputs held, parts of the body switched, the tether.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acts: Vec<(u64, Act)>,
    pub hash_every: u64,
    /// The hash after each `hash_every` ticks, in hexadecimal.
    pub hashes: Vec<String>,
}

/// What a run of a scenario gave.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// Every score term, by name.
    pub terms: BTreeMap<String, f64>,
    /// Everything in use that was not the fly.
    pub engineered: Vec<String>,
    pub recording: WorldRecording,
}

/// A small seeded generator for the scatter of starting places.
struct Dice(u64);

impl Dice {
    /// A number from 0 up to, not including, 1.
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1_u64 << 53) as f64
    }
}

impl Scenario {
    pub fn from_json(json: &str) -> Result<Self, SimError> {
        let scenario: Self =
            serde_json::from_str(json).map_err(|error| SimError::World(error.to_string()))?;
        if scenario.flies.is_empty() {
            return Err(SimError::World(format!(
                "{}: a scenario needs a fly",
                scenario.name
            )));
        }
        if scenario.seconds.is_nan() || scenario.seconds <= 0.0 {
            return Err(SimError::World(format!(
                "{}: a scenario runs for more than no time",
                scenario.name
            )));
        }
        if !scenario.optics.acceptance_deg.is_finite() || scenario.optics.acceptance_deg < 0.0 {
            return Err(SimError::World(format!(
                "{}: acceptance_deg ({}) must be finite and non-negative",
                scenario.name, scenario.optics.acceptance_deg
            )));
        }
        Ok(scenario)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a scenario is plain data")
    }

    /// The same scenario as its mirror image, left for right.
    pub fn mirrored(&self) -> Self {
        let across = |v: Vector| [v[0], -v[1], v[2]];
        let edit = |edit: &Edit| match edit {
            Edit::Add(thing) => {
                let mut thing = thing.clone();
                thing.position = across(thing.position);
                thing.velocity = across(thing.velocity);
                Edit::Add(thing)
            }
            Edit::Place {
                name,
                position,
                velocity,
            } => Edit::Place {
                name: name.clone(),
                position: across(*position),
                velocity: velocity.map(across),
            },
            Edit::Remove(name) => Edit::Remove(name.clone()),
        };
        let mut mirror = self.clone();
        if let Pattern::Stripes { turn_rate, .. } = &mut mirror.world.arena.wall {
            *turn_rate = -*turn_rate;
        }
        mirror.world.air.wind = across(mirror.world.air.wind);
        mirror.world.light.direction = across(mirror.world.light.direction);
        for thing in &mut mirror.world.things {
            thing.position = across(thing.position);
            thing.velocity = across(thing.velocity);
        }
        for start in &mut mirror.flies {
            start.position = across(start.position);
            start.yaw = -start.yaw;
        }
        for event in &mut mirror.events {
            event.edit = edit(&event.edit);
        }
        let mirror_channel = |name: &str| -> (String, f64) {
            let (channel, element) = name.split_once('.').map_or((name, ""), |(c, e)| (c, e));
            let flipped = if element.is_empty() {
                channel.to_owned()
            } else {
                format!("{channel}.{}", crate::harness::channels::mirrored(element))
            };
            let negates = matches!(
                (channel, element),
                (
                    "walk_turn"
                        | "walk_sideways"
                        | "flight_yaw"
                        | "flight_roll"
                        | "flow_roll"
                        | "flow_side"
                        | "loom_azimuth"
                        | "target_azimuth",
                    _
                ) | ("head", "yaw" | "roll")
                    | ("angular_velocity", "x" | "z")
                    | ("linear_acceleration" | "gravity_direction", "y")
            );
            (flipped, if negates { -1.0 } else { 1.0 })
        };
        mirror.inputs = self
            .inputs
            .iter()
            .map(|(name, &value)| {
                let (flipped, sign) = mirror_channel(name);
                (flipped, value * sign)
            })
            .collect();
        mirror.clock = self
            .clock
            .iter()
            .map(|(name, beat)| {
                let (flipped, sign) = mirror_channel(name);
                let mut beat = *beat;
                beat.value *= sign;
                (flipped, beat)
            })
            .collect();
        mirror
    }

    /// The clock that stands in for the fly as a comparison.
    pub fn clock(&self, tick_ms: f64) -> Result<Clock, SimError> {
        Clock::new(tick_ms, &self.clock)
    }

    /// Puts one mind per fly into the scenario's world, each in a reduced body
    /// at its starting place, with the scenario's inputs set. The seed places
    /// the flies within their scatter.
    pub fn stage<M: Mind + Send>(
        &self,
        minds: Vec<M>,
        seed: u64,
    ) -> Result<Simulation<M, FlyBody>, SimError> {
        if minds.len() != self.flies.len() {
            return Err(SimError::World(format!(
                "{} has {} flies and was given {} minds",
                self.name,
                self.flies.len(),
                minds.len()
            )));
        }
        let mut dice = Dice(seed);
        let mut creatures = Vec::with_capacity(minds.len());
        for (mind, start) in minds.into_iter().zip(&self.flies) {
            // Three rolls for every fly whether or not they are used, so that
            // one fly's scatter does not move the next one's.
            let (far, round, swing) = (dice.roll(), dice.roll(), dice.roll());
            let reach = start.scatter * far.sqrt();
            let angle = round * std::f64::consts::TAU;
            let position = [
                start.position[0] + reach * angle.cos(),
                start.position[1] + reach * angle.sin(),
                start.position[2],
            ];
            let yaw = start.yaw + start.swing * (2.0 * swing - 1.0);
            let body = FlyBody::new(self.body, mind.layout(), position, yaw);
            let mut creature = Creature::new(mind, body);
            for (channel, on) in &self.hear {
                creature.hear(channel, *on)?;
            }
            creatures.push(creature);
        }
        let mut simulation = Simulation::with_eyes(
            self.world.clone(),
            creatures,
            Eyes::from_optics(self.optics),
        )?;
        simulation.tether(self.tether);
        for (name, value) in &self.inputs {
            simulation.set_input(name, *value)?;
        }
        Ok(simulation)
    }

    /// Stages the scenario and runs it to its end.
    pub fn play<M: Mind + Send>(
        &self,
        minds: Vec<M>,
        seed: u64,
        hash_every: u64,
    ) -> Result<(Simulation<M, FlyBody>, Outcome), SimError> {
        self.play_and_watch(minds, seed, hash_every, |_| {})
    }

    /// As [`Scenario::play`], and after every tick `watch` is shown the
    /// simulation, to draw it or to keep a trace.
    pub fn play_and_watch<M: Mind + Send>(
        &self,
        minds: Vec<M>,
        seed: u64,
        hash_every: u64,
        mut watch: impl FnMut(&Simulation<M, FlyBody>),
    ) -> Result<(Simulation<M, FlyBody>, Outcome), SimError> {
        let mut live = Live::open(self, minds, seed, hash_every)?;
        while !live.ended() {
            live.step()?;
            watch(live.simulation());
        }
        Ok(live.finish())
    }

    /// Every score term for the first fly of a run.
    pub fn score<M: Mind + Send>(
        &self,
        simulation: &Simulation<M, FlyBody>,
    ) -> BTreeMap<String, f64> {
        let tally = simulation.tally(0);
        let state = simulation.creatures()[0].body().state();
        let mut terms = BTreeMap::new();
        let mut term = |name: &str, value: f64| {
            terms.insert(name.to_owned(), value);
        };
        term("ingested", tally.ingested);
        term("time_to_feed", tally.first_intake.unwrap_or(self.seconds));
        term("time_on_food", tally.on_food);
        term("proboscis_out", tally.proboscis_out);
        // How much more of the time the proboscis is out when there is food in
        // reach than when there is none. Something that does not sense the
        // food scores nothing here, however often its proboscis is out.
        let share = |part: f64, whole: f64| if whole > 0.0 { part / whole } else { 0.0 };
        term(
            "responds",
            if tally.with_food > 0.0 {
                share(tally.out_with_food, tally.with_food)
                    - share(tally.out_without_food, tally.without_food)
            } else {
                0.0
            },
        );
        term("crop", state.crop);
        term("energy", state.energy);
        term("path", tally.path);
        let from_start = [
            state.position[0] - tally.start[0],
            state.position[1] - tally.start[1],
        ];
        term("displacement", from_start[0].hypot(from_start[1]));
        term("turned", tally.turned);
        term("leaps", tally.leaps.len() as f64);
        term("struck", f64::from(u8::from(!tally.struck.is_empty())));
        if let Some([from, to]) = self.window {
            let inside: Vec<f64> = tally
                .leaps
                .iter()
                .copied()
                .filter(|&at| at >= from && at < to)
                .collect();
            let outside = tally.leaps.len() - inside.len();
            term("leaps_in_window", inside.len() as f64);
            term("leaps_outside", outside as f64);
            // A leap when something came, and at no other time.
            term(
                "answered",
                f64::from(u8::from(!inside.is_empty() && outside == 0)),
            );
            term(
                "latency",
                inside.first().map_or(to - from, |&first| first - from),
            );
        }
        let drum = self.world.arena.wall.turn_rate();
        if drum != 0.0 {
            // How fast it turned the way the wall's pattern turns, and that as
            // a fraction of the pattern's own rate.
            let with = tally.turned * drum.signum() / self.seconds;
            term("turn_with", with);
            term("turn_gain", with / drum.abs());
        }
        terms
    }
}

/// An edit whose positions and velocities are given from a body, taken to the
/// world's frame. Only the body's heading is used, not its tilt.
pub(super) fn from_fly(edit: &Edit, body: &dyn Body) -> Edit {
    let state = body.state();
    let (sin, cos) = state.yaw.sin_cos();
    let turn = |v: Vector| [v[0] * cos - v[1] * sin, v[0] * sin + v[1] * cos, v[2]];
    let place = |v: Vector| {
        let turned = turn(v);
        [
            state.position[0] + turned[0],
            state.position[1] + turned[1],
            state.position[2] + turned[2],
        ]
    };
    match edit {
        Edit::Add(thing) => {
            let mut thing = thing.clone();
            thing.position = place(thing.position);
            thing.velocity = turn(thing.velocity);
            Edit::Add(thing)
        }
        Edit::Place {
            name,
            position,
            velocity,
        } => Edit::Place {
            name: name.clone(),
            position: place(*position),
            velocity: velocity.map(turn),
        },
        Edit::Remove(name) => Edit::Remove(name.clone()),
    }
}

impl WorldRecording {
    pub fn from_json(json: &str) -> Result<Self, SimError> {
        serde_json::from_str(json).map_err(|error| SimError::Recording(error.to_string()))
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a recording is plain data")
    }

    /// Makes the run again with these minds, which must be as they were at the
    /// start of the recorded run, and checks the hash of everything wherever
    /// the recording has one. Stops at the first that differs.
    pub fn replay<M: Mind + Send>(
        &self,
        minds: Vec<M>,
    ) -> Result<Simulation<M, FlyBody>, SimError> {
        let mut simulation = self.scenario.stage(minds, self.seed)?;
        if simulation.tick_ms() != self.tick_ms {
            return Err(SimError::Recording(format!(
                "the recording was made at a tick of {} ms and the minds given have one of {} ms",
                self.tick_ms,
                simulation.tick_ms()
            )));
        }
        let mut next = 0;
        let mut next_act = 0;
        let mut hashes = self.hashes.iter();
        for tick in 0..self.ticks {
            while next < self.edits.len() && self.edits[next].0 == tick {
                simulation.edit(self.edits[next].1.clone())?;
                next += 1;
            }
            while next_act < self.acts.len() && self.acts[next_act].0 == tick {
                super::live::apply(&mut simulation, &self.acts[next_act].1)?;
                next_act += 1;
            }
            simulation.tick()?;
            if self.hash_every > 0 && (tick + 1) % self.hash_every == 0 {
                let found = format!("{:016x}", simulation.state_hash());
                let Some(expected) = hashes.next() else {
                    return Err(SimError::Recording(
                        "the recording has fewer hashes than its length needs".to_owned(),
                    ));
                };
                if &found != expected {
                    return Err(SimError::Diverged {
                        tick: tick + 1,
                        expected: expected.clone(),
                        found,
                    });
                }
            }
        }
        Ok(simulation)
    }
}
