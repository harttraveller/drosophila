//! A film: one fly of one arm simulated again, with what a view needs to draw
//! it at every tick.
//!
//! A report keeps nothing for a fly but its seed, so a fly is looked at by
//! simulating it again. The run is the same one, tick for tick, and the film
//! holds where every body and every thing was, what happened when, and every
//! reading as a trace.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::experiment::{Bench, Experiment, Meter, Protocol, Step, Trace};
use crate::harness::Layout;
use crate::sim::body::Body;
use crate::sim::{Edit, Scenario, SimError, Thing};

/// A body at one tick. Lengths in mm, angles in radians.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub airborne: bool,
    /// How far out the proboscis is, 0 to 1.
    pub proboscis: f32,
    /// Where the first tripod of legs is in its stepping cycle, 0 to 1, and how
    /// fast the body walks, mm/s.
    pub leg_phase: f32,
    pub speed: f32,
}

/// Everything at one tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub flies: Vec<Pose>,
    /// For each thing in the world at this tick: its place in [`Film::things`]
    /// and where it is.
    pub things: Vec<(u32, [f32; 3])>,
    /// For each fly, where each part of its body is drawn
    /// ([`Body::poses`]): the root, then every link. Empty if no body gives
    /// any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Vec<[f32; 7]>>,
}

/// Something that happened at a tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub tick: u64,
    /// `world` (a thing put in, taken out or moved), `leap`, `struck` or
    /// `intake`.
    pub kind: String,
    pub label: String,
}

/// One fly's run, to draw. See the module's documentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Film {
    pub experiment: String,
    pub arm: String,
    pub seed: u64,
    pub tick_ms: f64,
    pub seconds: f64,
    /// What the arm changes beyond the experiment's base.
    pub changes: Vec<String>,
    /// The scenario as it was played: the arm's own, and its mirror image if the
    /// seed asked for that. `None` for an experiment on the brain alone, which
    /// has no frames either.
    pub scenario: Option<Scenario>,
    /// Every thing that was in the world at some tick, as it first was.
    pub things: Vec<Thing>,
    pub frames: Vec<Frame>,
    pub marks: Vec<Mark>,
    /// Every reading, tick by tick.
    pub trace: Trace,
    pub measures: BTreeMap<String, f64>,
    /// What in the run was not the fly's own.
    pub engineered: Vec<String>,
}

impl Bench<'_> {
    /// Simulates one fly of one arm of an experiment again and returns its
    /// film.
    pub fn film(&self, experiment: &Experiment, arm: &str, seed: u64) -> Result<Film, SimError> {
        let wrong = |message: String| SimError::World(message);
        let arms = experiment.arms()?;
        let variant = arms
            .iter()
            .find(|variant| variant.name == arm)
            .ok_or_else(|| wrong(format!("{}: no variant called {arm}", experiment.name)))?;
        let base = super::Variant {
            extends: experiment.base.clone(),
            ..super::Variant::default()
        }
        .resolved(&[])?
        .changes();
        let changes = variant
            .changes()
            .into_iter()
            .filter(|line| !base.contains(line))
            .collect();

        let mut fly = self.fly(variant, experiment.tick_ms, seed)?;
        let mut watched = Vec::with_capacity(experiment.read.len());
        for (name, selector) in &experiment.read {
            let rows = self
                .file
                .neurons()
                .select(selector)
                .map_err(|error| wrong(format!("{}: read {name}: {error}", experiment.name)))?;
            if rows.is_empty() {
                return Err(wrong(format!(
                    "{}: read {name} picks no neuron",
                    experiment.name
                )));
            }
            watched.push((name.clone(), fly.watch(&rows)?, rows.len()));
        }
        let volts = Arc::new(experiment.voltage_groups(self.file)?);
        let mut meter = Meter::new(&Layout::new(), &watched, &volts, experiment.tick_ms, true);
        let mut film = Film {
            experiment: experiment.name.clone(),
            arm: arm.to_owned(),
            seed,
            tick_ms: experiment.tick_ms,
            seconds: 0.0,
            changes,
            scenario: None,
            things: Vec::new(),
            frames: Vec::new(),
            marks: Vec::new(),
            trace: Trace {
                tick_ms: experiment.tick_ms,
                series: BTreeMap::new(),
            },
            measures: BTreeMap::new(),
            engineered: Vec::new(),
        };
        let to_tick = |seconds: f64| (seconds * 1000.0 / experiment.tick_ms).round() as u64;
        match &experiment.protocol {
            Protocol::Brain {
                seconds,
                steps,
                window,
            } => {
                let mut all = vec![Step {
                    from: 0.0,
                    until: None,
                    sensors: variant.sensors.clone(),
                    hold: Vec::new(),
                }];
                all.extend(steps.iter().cloned());
                let run = self.brain(fly, meter, *seconds, &all, &variant.light, *window)?;
                film.seconds = *seconds;
                film.measures = run.measures;
                if let Some(trace) = run.trace {
                    film.trace = trace;
                }
            }
            Protocol::World { scenario, .. } => {
                let scenario = scenario.as_deref().ok_or_else(|| {
                    wrong(format!(
                        "{}: the world protocol has no scenario",
                        experiment.name
                    ))
                })?;
                let scenario = variant.scenario(scenario)?;
                let mut things: Vec<Thing> = Vec::new();
                let mut frames = Vec::new();
                let (simulation, outcome) =
                    scenario.play_and_watch(vec![fly], seed, 0, |simulation| {
                        meter.read(simulation.creatures()[0].fly(), simulation.acted(0), true);
                        let flies = simulation
                            .creatures()
                            .iter()
                            .map(|creature| {
                                let state = creature.body().state();
                                Pose {
                                    position: state.position.map(|value| value as f32),
                                    yaw: state.yaw as f32,
                                    pitch: state.pitch as f32,
                                    roll: state.roll as f32,
                                    airborne: state.airborne(),
                                    proboscis: state.proboscis as f32,
                                    leg_phase: state.leg_phase as f32,
                                    speed: state.speed.hypot(state.side_speed) as f32,
                                }
                            })
                            .collect();
                        let mut placed = Vec::with_capacity(simulation.world.things.len());
                        for thing in &simulation.world.things {
                            let index = things
                                .iter()
                                .position(|known| known.name == thing.name)
                                .unwrap_or_else(|| {
                                    things.push(thing.clone());
                                    things.len() - 1
                                });
                            placed.push((index as u32, thing.position.map(|value| value as f32)));
                        }
                        let mut parts: Vec<Vec<[f32; 7]>> = Vec::new();
                        let mut poses = Vec::new();
                        for creature in simulation.creatures() {
                            poses.clear();
                            creature.body().poses(&mut poses);
                            parts.push(
                                poses
                                    .iter()
                                    .map(|pose| pose.map(|value| value as f32))
                                    .collect(),
                            );
                        }
                        if parts.iter().all(Vec::is_empty) {
                            parts.clear();
                        }
                        frames.push(Frame {
                            flies,
                            things: placed,
                            parts,
                        });
                    })?;
                let (measures, trace) = meter.finish();
                film.seconds = scenario.seconds;
                film.measures = measures;
                film.measures.extend(outcome.terms);
                if let Some(trace) = trace {
                    film.trace = trace;
                }
                film.engineered = outcome.engineered;
                for (tick, edit) in simulation.edits() {
                    let label = match edit {
                        Edit::Add(thing) => format!("{} appears", thing.name),
                        Edit::Remove(name) => format!("{name} is taken away"),
                        Edit::Place { name, .. } => format!("{name} is moved"),
                    };
                    film.marks.push(Mark {
                        tick: *tick,
                        kind: "world".to_owned(),
                        label,
                    });
                }
                let tally = simulation.tally(0);
                for (times, kind, label) in [
                    (&tally.leaps, "leap", "leaves the ground"),
                    (&tally.struck, "struck", "struck"),
                ] {
                    for &at in times {
                        film.marks.push(Mark {
                            tick: to_tick(at),
                            kind: kind.to_owned(),
                            label: label.to_owned(),
                        });
                    }
                }
                if let Some(at) = tally.first_intake {
                    film.marks.push(Mark {
                        tick: to_tick(at),
                        kind: "intake".to_owned(),
                        label: "first intake".to_owned(),
                    });
                }
                film.marks.sort_by_key(|mark| mark.tick);
                film.things = things;
                film.frames = frames;
                film.scenario = Some(outcome.recording.scenario);
            }
        }
        Ok(film)
    }
}

impl Film {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a film is plain data")
    }
}
