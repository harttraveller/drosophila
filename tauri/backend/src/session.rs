//! A simulation that runs now: one scenario, stepped on a thread of its own.
//!
//! The thread owns the simulation and its clock; nothing else steps it. What
//! the frontend asks for (a pace, a number of ticks, something done to the
//! world or to the fly) is put in a queue and taken up between two ticks, and
//! each thing done is written to the session's log with the tick it came
//! before. What the frontend draws comes back two ways:
//!
//! - a **snapshot**, small and binary, of what changes every tick: where every
//!   body and thing is, what the brain commands, what the body senses, the
//!   rates of the gauges, and where each part of a body that has parts is. The thread keeps only the latest; one that is
//!   replaced before it was fetched is counted as dropped, and the simulation
//!   never waits for the view.
//! - the **description**, as JSON, of what changes rarely: the scenario, the
//!   things in the world, the switches, the log, the scores. Its `structure`
//!   number goes up whenever the shape of the snapshot changes, and the
//!   snapshot carries the number it was made under.
//!
//! A simulation need not be of a scenario: with none it is one fly in an empty
//! arena, with nothing supplied and nothing planned ([`OPEN`]). How long it
//! runs before it stops by itself is set apart from the scenario, and can be
//! not at all ([`RunFor`]).
//!
//! While recording is on, the snapshot of every tick is also kept, up to a size, so that the view can
//! look back at what has been simulated. Looking back changes nothing: the
//! simulation stays where it is.
//!
//! The pace is a fraction of real time, or as fast as it runs. When the brain
//! is slower than the pace asked for, the world slows down and the factor
//! says so: a tick is never skipped.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use drosophila_core::bench::{Bench, Variant};
use drosophila_core::data::{GraphFile, Selector};
use drosophila_core::harness::{Direction, Harness};
use drosophila_core::kernel::Model;
use drosophila_core::sim::body::Body;
use drosophila_core::sim::{
    Act, BodyKind, Edit, Fly, Gauges, Live, Scenario, SimError, Start, WorldRecording,
};
use serde::Deserialize;
use serde_json::{Value, json};

/// The length of a tick, ms, unless a session is opened with another: the one
/// the experiments use.
pub const TICK_MS: f64 = 20.0;
/// The shortest and the longest tick a session may be opened with, ms.
pub const TICKS: [f64; 2] = [0.5, 100.0];
/// The seconds a gauge's rate is taken over.
const WINDOW: f64 = 0.5;
/// The hash of everything is kept after every so many seconds of the
/// simulation's time: 50 ticks of 20 ms.
const HASH_SECONDS: f64 = 1.0;
/// The most snapshots made in a second of wall time.
const SNAPSHOTS: f64 = 60.0;
/// The most bytes of past snapshots that are kept; the oldest go first. At
/// 15 kB a tick this is about six minutes of simulated time at a tick of
/// 20 ms, and 18 seconds at a tick of 1 ms.
const KEPT_BYTES: usize = 256 << 20;

/// The first four bytes of a snapshot, and the version of its layout.
pub const MAGIC: u32 = 0x594C_4644;
pub const VERSION: u32 = 2;
/// The bytes before a snapshot's sections.
pub const HEADER: usize = 64;
/// The numbers kept for each fly and for each thing.
pub const FLY: [&str; 12] = [
    "x",
    "y",
    "z",
    "yaw",
    "pitch",
    "roll",
    "airborne",
    "proboscis",
    "leg_phase",
    "speed",
    "energy",
    "crop",
];
pub const THING: [&str; 4] = ["x", "y", "z", "amount"];
/// The numbers kept for each part of a body that has parts: where it is and
/// how it is turned (a unit quaternion, scalar first).
pub const PART: [&str; 7] = ["x", "y", "z", "qw", "qx", "qy", "qz"];

/// The simulation that is not of a scenario: one fly in the middle of an empty
/// arena. Nothing is held on it and nothing happens that is not done by hand.
/// Its length is not used: how long it runs is set by [`RunFor`].
pub const OPEN: &str = r#"{
  "name": "no scenario",
  "about": "One fly in an empty arena. Nothing is supplied and nothing is planned: put things in and see what the fly does. It walks only if its brain says so; to supply the walking drive as an experimenter, hold walk_drive under Not the fly.",
  "seconds": 60.0,
  "flies": [{"position": [0.0, 0.0, 0.0]}],
  "primary": "path"
}"#;

/// How long a session runs before it stops by itself.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunFor {
    /// The length of its scenario; without a scenario, not at all.
    #[default]
    Scenario,
    /// Until it is paused.
    Indefinite,
    /// This many simulated seconds.
    Seconds(f64),
}

/// How fast a session runs.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pace {
    Paused,
    /// This many simulated seconds for each second of wall time, at most.
    Times(f64),
    /// As fast as it runs.
    Fast,
}

/// A group of neurons to watch, as the frontend names it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Watched {
    pub name: String,
    pub selector: Selector,
}

/// What a session is asked to do between two ticks.
pub enum Request {
    Act(Act),
    Watch(Watched),
    RunFor(RunFor),
    /// Whether the snapshot of every tick is kept to look back at.
    Record(bool),
    /// The recording up to here.
    Recording(Sender<WorldRecording>),
    /// The world as it stands, as a scenario of this name.
    Scenario(String, Sender<Scenario>),
}

struct Inbox {
    pace: Pace,
    /// Ticks still owed to requests for single ticks.
    steps: u64,
    requests: VecDeque<Request>,
    stop: bool,
}

struct Latest {
    bytes: Option<Arc<Vec<u8>>>,
    taken: bool,
    dropped: u32,
}

/// The snapshot of each tick made so far, oldest first, as far back as they
/// are kept. The ticks are consecutive.
#[derive(Default)]
struct Past {
    snapshots: VecDeque<(u64, Arc<Vec<u8>>)>,
    bytes: usize,
}

struct Shared {
    inbox: Mutex<Inbox>,
    wake: Condvar,
    latest: Mutex<Latest>,
    past: Mutex<Past>,
    description: Mutex<Arc<Value>>,
}

/// A session: the handle the backend keeps. Dropping it ends the thread.
pub struct Session {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

/// One section of a snapshot: `count` items of `width` 32-bit floats each,
/// starting `offset` bytes in.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub name: &'static str,
    pub offset: usize,
    pub count: usize,
    pub width: usize,
}

/// Where each section of a snapshot is, for these numbers of flies, things,
/// actuator values, gauges, sensor values and parts of bodies.
pub fn layout(
    flies: usize,
    things: usize,
    acted: usize,
    gauges: usize,
    sensed: usize,
    parts: usize,
) -> Vec<Section> {
    let mut offset = HEADER;
    [
        ("flies", flies, FLY.len()),
        ("things", things, THING.len()),
        ("acted", acted, 1),
        ("gauges", gauges, 3),
        ("sensed", sensed, 1),
        ("parts", parts, PART.len()),
    ]
    .into_iter()
    .map(|(name, count, width)| {
        let section = Section {
            name,
            offset,
            count,
            width,
        };
        offset += count * width * 4;
        section
    })
    .collect()
}

/// What goes in a snapshot's header.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Header {
    pub tick: u64,
    pub structure: u64,
    pub seconds: f64,
    /// Simulated seconds for each second of wall time, over the last second.
    pub factor: f32,
    /// Wall milliseconds one tick took to compute.
    pub compute_ms: f32,
    /// The whole network's spikes per second.
    pub spikes: f32,
    pub dropped: u32,
    /// 1 running, 2 the time it was set to run for is up, 4 stopped by an error, 8 as
    /// fast as it runs.
    pub flags: u32,
    /// The pace asked for: a fraction of real time, 0 paused, -1 as fast as
    /// it runs.
    pub pace: f32,
}

/// A snapshot's bytes: the header, then each section's numbers, all
/// little-endian.
pub fn encode(header: &Header, sections: [&[f32]; 6], flies: u32, things: u32) -> Vec<u8> {
    let floats: usize = sections.iter().map(|section| section.len()).sum();
    let mut out = Vec::with_capacity(HEADER + floats * 4);
    out.extend(MAGIC.to_le_bytes());
    out.extend(VERSION.to_le_bytes());
    out.extend(header.tick.to_le_bytes());
    out.extend(header.structure.to_le_bytes());
    out.extend(header.seconds.to_le_bytes());
    out.extend(header.factor.to_le_bytes());
    out.extend(header.compute_ms.to_le_bytes());
    out.extend(header.spikes.to_le_bytes());
    out.extend(header.dropped.to_le_bytes());
    out.extend(header.flags.to_le_bytes());
    out.extend(header.pace.to_le_bytes());
    out.extend(flies.to_le_bytes());
    out.extend(things.to_le_bytes());
    debug_assert_eq!(out.len(), HEADER);
    for section in sections {
        for value in section {
            out.extend(value.to_le_bytes());
        }
    }
    out
}

/// Every constant of the model a simulation runs with: its name, unit and
/// meaning, its value, the published one, the one the presets alone give, and
/// whether it was set by hand.
fn model_told(presets: &Variant, variant: &Variant) -> Result<Value, SimError> {
    let published = Model::shiu();
    let preset = presets.model(published)?;
    let runs = variant.model(published)?;
    Ok(Value::Array(
        Model::NAMES
            .iter()
            .enumerate()
            .map(|(index, name)| {
                json!({
                    "name": name,
                    "unit": Model::UNITS[index],
                    "about": Model::ABOUT[index],
                    "value": runs.get(name),
                    "published": published.get(name),
                    "preset": preset.get(name),
                })
            })
            .collect(),
    ))
}

impl Session {
    /// Stages a scenario, or the open world if no file is given, under the
    /// presets named and starts its thread, paused. Each fly of the scenario
    /// gets a brain of its own; the first has the seed given and each next
    /// one the seed after.
    #[allow(clippy::too_many_arguments)]
    pub fn open(
        file: &Arc<GraphFile>,
        harness: &Harness,
        path: Option<&Path>,
        seed: u64,
        base: &[String],
        watch: &[Watched],
        run_for: RunFor,
        record: bool,
        body: Option<BodyKind>,
        tick_ms: Option<f64>,
        model: &BTreeMap<String, f64>,
    ) -> Result<Self, String> {
        let tick_ms = tick_ms.unwrap_or(TICK_MS);
        if !(TICKS[0]..=TICKS[1]).contains(&tick_ms) {
            return Err(format!(
                "a tick of {tick_ms} ms: it may be from {} to {} ms",
                TICKS[0], TICKS[1]
            ));
        }
        let wrong = |error: &dyn std::fmt::Display| match path {
            Some(path) => format!("{}: {error}", path.display()),
            None => error.to_string(),
        };
        let text = match path {
            Some(path) => std::fs::read_to_string(path).map_err(|error| wrong(&error))?,
            None => OPEN.to_owned(),
        };
        let mut scenario = Scenario::from_json(&text).map_err(|error| wrong(&error))?;
        // The body asked for takes the place of the one the scenario names.
        if let Some(body) = body {
            scenario.body = body;
        }
        // The presets, and over them the constants set by hand.
        let presets = Variant {
            extends: base.to_vec(),
            ..Variant::default()
        }
        .resolved(&[])
        .map_err(|error| wrong(&error))?;
        let variant = Variant {
            extends: base.to_vec(),
            model: model.clone(),
            ..Variant::default()
        }
        .resolved(&[])
        .map_err(|error| wrong(&error))?;
        let model_told = model_told(&presets, &variant).map_err(|error| wrong(&error))?;
        let bench = Bench {
            file: file.as_ref(),
            harness,
        };
        let mut flies: Vec<Fly<f32>> = Vec::with_capacity(scenario.flies.len());
        for index in 0..scenario.flies.len() {
            let fly = bench
                .fly(&variant, tick_ms, seed + index as u64)
                .map_err(|error| wrong(&error))?;
            flies.push(fly);
        }
        let Some(first) = flies.first_mut() else {
            return Err(wrong(&"the scenario has no fly"));
        };
        let mut gauges = Gauges::for_actions(first, file, WINDOW).map_err(|error| wrong(&error))?;
        let mut log = Vec::new();
        for watched in watch {
            if let Err(error) = gauges.add(first, file, &watched.name, &watched.selector) {
                log.push(json!({ "tick": 0, "kind": "refused", "text": error.to_string() }));
            }
        }
        let scenario = variant.scenario(&scenario).map_err(|error| wrong(&error))?;
        let hash_every = ((HASH_SECONDS * 1000.0 / tick_ms).round() as u64).max(1);
        let live = Live::open(&scenario, flies, seed, hash_every).map_err(|error| wrong(&error))?;
        let events = {
            let layout = live.simulation().creatures()[0].fly().layout();
            let mut slot = 0;
            let mut events = Vec::new();
            for channel in layout.channels() {
                if channel.direction != Direction::Actuator {
                    continue;
                }
                if channel.event {
                    events.extend(slot..slot + channel.elements.len());
                }
                slot += channel.elements.len();
            }
            events
        };
        let shared = Arc::new(Shared {
            inbox: Mutex::new(Inbox {
                pace: Pace::Paused,
                steps: 0,
                requests: VecDeque::new(),
                stop: false,
            }),
            wake: Condvar::new(),
            latest: Mutex::new(Latest {
                bytes: None,
                taken: true,
                dropped: 0,
            }),
            past: Mutex::new(Past::default()),
            description: Mutex::new(Arc::new(Value::Null)),
        });
        let mut runner = Runner {
            shared: Arc::clone(&shared),
            file: Arc::clone(file),
            names: names(&live),
            live,
            gauges,
            path: path.map(Path::to_path_buf),
            base: base.to_vec(),
            set: model.clone(),
            model: model_told,
            changes: variant.changes(),
            log,
            structure: 1,
            error: None,
            pace: Pace::Paused,
            compute_ms: 0.0,
            recent: VecDeque::new(),
            factor: 0.0,
            seen: Seen::default(),
            limit: None,
            noted: None,
            record,
            fired: BTreeMap::new(),
            events,
            eras: Vec::new(),
            shape: None,
        };
        // The first description and snapshot are there before this returns.
        runner.run_for(run_for)?;
        runner.keep();
        runner.describe();
        runner.publish(false);
        let thread = std::thread::Builder::new()
            .name("simulation".to_owned())
            .spawn(move || runner.run())
            .map_err(|error| error.to_string())?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }

    fn with_inbox(&self, change: impl FnOnce(&mut Inbox)) {
        change(&mut self.shared.inbox.lock().expect("no holder panics"));
        self.shared.wake.notify_all();
    }

    pub fn pace(&self, pace: Pace) -> Result<(), String> {
        if let Pace::Times(times) = pace
            && !(times.is_finite() && times > 0.0)
        {
            return Err(format!("{times} is not a pace"));
        }
        self.with_inbox(|inbox| inbox.pace = pace);
        Ok(())
    }

    /// Exactly this many ticks, whatever the pace, and then as before.
    pub fn step(&self, ticks: u64) {
        self.with_inbox(|inbox| inbox.steps += ticks);
    }

    pub fn ask(&self, request: Request) {
        self.with_inbox(|inbox| inbox.requests.push_back(request));
    }

    /// The description, as it last was.
    pub fn description(&self) -> Arc<Value> {
        Arc::clone(&self.shared.description.lock().expect("no holder panics"))
    }

    /// The snapshot of a tick that has been made, if it is still kept.
    pub fn snapshot_at(&self, tick: u64) -> Option<Arc<Vec<u8>>> {
        let past = self.shared.past.lock().expect("no holder panics");
        let index = past
            .snapshots
            .binary_search_by_key(&tick, |&(stored, _)| stored)
            .ok()?;
        past.snapshots
            .get(index)
            .map(|(_, bytes)| Arc::clone(bytes))
    }

    /// The latest snapshot. Taking it marks it as seen.
    pub fn snapshot(&self) -> Option<Arc<Vec<u8>>> {
        let mut latest = self.shared.latest.lock().expect("no holder panics");
        latest.taken = true;
        latest.bytes.clone()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.with_inbox(|inbox| inbox.stop = true);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What does not change while a session runs: the names of every value.
fn names(live: &Live<Fly<f32>>) -> Value {
    let simulation = live.simulation();
    let layout = simulation.creatures()[0].fly().layout();
    let mut offset = 0;
    let mut sensors = Vec::new();
    for channel in layout.channels() {
        if channel.direction != Direction::Sensor {
            continue;
        }
        let count = channel.elements.len();
        // The ommatidia are named by the eyes below, not one by one here.
        let elements = (count <= 64).then_some(&channel.elements);
        sensors.push(json!({
            "name": channel.name,
            "unit": channel.unit,
            "low": channel.low,
            "high": channel.high,
            "offset": offset,
            "count": count,
            "elements": elements,
        }));
        offset += count;
    }
    let eyes: Vec<Vec<(u8, u8, Option<usize>)>> = [(0, "left"), (1, "right")]
        .iter()
        .map(|(eye, side)| {
            simulation
                .eyes()
                .hexes(*eye)
                .iter()
                .map(|&(hex1, hex2)| {
                    let element = format!("{side}.{hex1:02}_{hex2:02}");
                    (hex1, hex2, layout.slot("ommatidium", &element))
                })
                .collect()
        })
        .collect();
    let events: Vec<&str> = layout
        .channels()
        .iter()
        .filter(|channel| channel.direction == Direction::Actuator && channel.event)
        .map(|channel| channel.name)
        .collect();
    // The range of each actuator value, in the order of the values.
    let ranges: Vec<[f64; 2]> = layout
        .channels()
        .iter()
        .filter(|channel| channel.direction == Direction::Actuator)
        .flat_map(|channel| channel.elements.iter().map(|_| [channel.low, channel.high]))
        .collect();
    json!({
        "actuators": layout.names(Direction::Actuator),
        "actuator_ranges": ranges,
        "events": events,
        "sensors": sensors,
        "eyes": eyes,
        "fly_fields": FLY,
        "thing_fields": THING,
        "part_fields": PART,
    })
}

/// What had happened by the last tick, to tell what the next one adds.
#[derive(Default)]
struct Seen {
    edits: usize,
    leaps: usize,
    struck: usize,
    fed: bool,
}

struct Runner {
    shared: Arc<Shared>,
    file: Arc<GraphFile>,
    live: Live<Fly<f32>>,
    gauges: Gauges,
    names: Value,
    /// The scenario's file; none for the open world.
    path: Option<PathBuf>,
    base: Vec<String>,
    /// The constants of the model set by hand, over the presets.
    set: BTreeMap<String, f64>,
    /// Every constant of the model as it runs, to tell.
    model: Value,
    changes: Vec<String>,
    log: Vec<Value>,
    structure: u64,
    error: Option<String>,
    pace: Pace,
    compute_ms: f64,
    /// When each of the last ticks ended, to measure the real-time factor.
    recent: VecDeque<Instant>,
    factor: f64,
    seen: Seen,
    /// The tick it stops at by itself, if any, and the one it has stopped at.
    limit: Option<u64>,
    noted: Option<u64>,
    /// Whether the snapshot of every tick is kept.
    record: bool,
    /// For each actuator value that is an event: the last tick it fired at.
    fired: BTreeMap<usize, u64>,
    /// Which actuator values are events.
    events: Vec<usize>,
    /// Each stretch of ticks whose snapshots have one shape: the tick it
    /// starts at, the things in the world then, the gauges, the sections.
    eras: Vec<Value>,
    /// What the present era's shape is told by.
    shape: Option<String>,
}

/// A thing done by hand, in a few words.
fn words(act: &Act) -> String {
    match act {
        Act::Edit(Edit::Add(thing)) => format!("{} put in", thing.name),
        Act::Edit(Edit::Remove(name)) => format!("{name} taken out"),
        Act::Edit(Edit::Place { name, .. }) => format!("{name} moved"),
        Act::Input {
            name,
            value: Some(value),
        } => format!("{name} held at {value}"),
        Act::Input { name, value: None } => format!("{name} let go"),
        Act::Part { name, on, value } => match (on, value) {
            (true, Some(value)) => format!("{name} on, {value}"),
            (true, None) => format!("{name} on"),
            (false, _) => format!("{name} off"),
        },
        Act::Tether(tether) => format!("tether: {tether:?}").to_lowercase(),
    }
}

impl Runner {
    /// The length of this session's tick, ms.
    fn tick_ms(&self) -> f64 {
        self.live.simulation().tick_ms()
    }

    fn note(&mut self, kind: &str, text: impl Into<String>) {
        let tick = self.live.simulation().ticks();
        self.log
            .push(json!({ "tick": tick, "kind": kind, "text": text.into() }));
    }

    /// Sets how long it runs before it stops by itself.
    fn run_for(&mut self, run_for: RunFor) -> Result<(), String> {
        self.limit = match run_for {
            RunFor::Scenario if self.path.is_some() => Some(self.live.length()),
            RunFor::Scenario | RunFor::Indefinite => None,
            RunFor::Seconds(seconds) => {
                if !(seconds.is_finite() && seconds > 0.0) {
                    return Err(format!("{seconds} s is not a length of time to run for"));
                }
                Some(((seconds * 1000.0 / self.tick_ms()).round() as u64).max(1))
            }
        };
        // A time that has passed already is not stopped at.
        let ticks = self.live.simulation().ticks();
        self.noted = self.limit.filter(|&limit| limit <= ticks);
        Ok(())
    }

    /// Whether the time it was set to run for is up.
    fn time_up(&self) -> bool {
        self.limit
            .is_some_and(|limit| self.live.simulation().ticks() >= limit)
    }

    fn answer(&mut self, request: Request) {
        match request {
            Request::Act(act) => {
                let said = words(&act);
                // Moving a thing again and again is one line in the log.
                let moved = matches!(&act, Act::Edit(Edit::Place { .. }));
                let again = moved
                    && self.log.last().is_some_and(|last| {
                        last["kind"] == "act" && last["text"].as_str() == Some(said.as_str())
                    });
                match self.live.act(act) {
                    Ok(_) if again => {}
                    Ok(_) => self.note("act", said),
                    Err(error) => self.note("refused", format!("{said}: {error}")),
                }
                // A change to the world made by hand is not one the scenario
                // made: it is not noted again at the next tick.
                self.seen.edits = self.live.simulation().edits().len();
                self.structure += 1;
            }
            Request::Watch(watched) => {
                let fly = self.live.simulation_mut().creature_mut(0).fly_mut();
                match self
                    .gauges
                    .add(fly, &self.file, &watched.name, &watched.selector)
                {
                    Ok(()) => self.note("watch", format!("watching {}", watched.name)),
                    Err(error) => self.note("refused", error.to_string()),
                }
                self.structure += 1;
            }
            Request::RunFor(run_for) => {
                if let Err(error) = self.run_for(run_for) {
                    self.note("refused", error);
                }
                self.structure += 1;
            }
            Request::Record(on) => {
                if on == self.record {
                    return;
                }
                self.record = on;
                // A new stretch of ticks starts here, or what was kept goes.
                self.shape = None;
                if on {
                    self.keep();
                } else {
                    let mut past = self.shared.past.lock().expect("no holder panics");
                    past.snapshots.clear();
                    past.bytes = 0;
                    self.eras.clear();
                }
                self.structure += 1;
            }
            Request::Recording(reply) => {
                let _ = reply.send(self.live.recording());
            }
            Request::Scenario(name, reply) => {
                let simulation = self.live.simulation();
                let mut scenario = self.live.scenario().clone();
                scenario.name = name;
                scenario.world = simulation.world.clone();
                scenario.flies = simulation
                    .creatures()
                    .iter()
                    .map(|creature| {
                        let state = creature.body().state();
                        Start {
                            position: state.position,
                            yaw: state.yaw,
                            scatter: 0.0,
                            swing: 0.0,
                        }
                    })
                    .collect();
                scenario.inputs = simulation
                    .inputs()
                    .map(|(name, value)| (name.to_owned(), value))
                    .collect();
                // What was to come is not part of how things stand.
                scenario.events.clear();
                scenario.tether = simulation.tethered();
                let _ = reply.send(scenario);
            }
        }
    }

    /// One tick, and what it added to the log.
    fn tick(&mut self) {
        let started = Instant::now();
        if let Err(error) = self.live.step() {
            self.error = Some(error.to_string());
            self.note("error", error.to_string());
            self.structure += 1;
            return;
        }
        self.gauges
            .read(self.live.simulation().creatures()[0].fly());
        let took = started.elapsed().as_secs_f64() * 1000.0;
        self.compute_ms += 0.2 * (took - self.compute_ms);
        let now = Instant::now();
        self.recent.push_back(now);
        while self
            .recent
            .front()
            .is_some_and(|then| now.duration_since(*then) > Duration::from_secs(1))
        {
            self.recent.pop_front();
        }
        if let Some(first) = self.recent.front()
            && self.recent.len() > 1
        {
            let wall = now.duration_since(*first).as_secs_f64();
            self.factor = (self.recent.len() - 1) as f64 * self.tick_ms() / 1000.0 / wall.max(1e-9);
        }

        let simulation = self.live.simulation();
        let acted = simulation.acted(0);
        for &slot in &self.events {
            if acted.get(slot).is_some_and(|&value| value >= 0.5) {
                self.fired.insert(slot, simulation.ticks());
            }
        }
        let tally = simulation.tally(0);
        let (leaps, struck, fed) = (
            tally.leaps.len(),
            tally.struck.len(),
            tally.first_intake.is_some(),
        );
        let fresh: Vec<String> = simulation.edits()[self.seen.edits..]
            .iter()
            .map(|(_, edit)| words(&Act::Edit(edit.clone())))
            .collect();
        let edits = simulation.edits().len();
        // A change to the world made by the scenario, not by hand, since what
        // is done by hand is noted when it is done.
        for text in fresh {
            self.note("world", text);
            self.structure += 1;
        }
        self.seen.edits = edits;
        if leaps > self.seen.leaps {
            self.note("leap", "leaves the ground");
        }
        if struck > self.seen.struck {
            self.note("struck", "struck");
        }
        if fed && !self.seen.fed {
            self.note("intake", "first intake");
        }
        self.seen.leaps = leaps;
        self.seen.struck = struck;
        self.seen.fed = fed;
        self.keep();
    }

    fn describe(&self) {
        let simulation = self.live.simulation();
        let scenario = self.live.scenario();
        let world = &simulation.world;
        let body = simulation.creatures()[0].body();
        // The switches that act on this body.
        let parts: Vec<Value> = body
            .switched()
            .iter()
            .filter_map(|name| {
                let (stand_in, on, value) = body.parts().get(name)?;
                Some(json!({ "name": name, "stand_in": stand_in, "on": on, "value": value }))
            })
            .collect();
        let inputs: BTreeMap<&str, f64> = simulation.inputs().collect();
        let gauges = self.gauges_told();
        let sections = self.sections_told();
        // The first and the last tick kept, and what they take in memory.
        let (kept, kept_bytes) = {
            let past = self.shared.past.lock().expect("no holder panics");
            let ends = past.snapshots.front().zip(past.snapshots.back());
            (ends.map(|(first, last)| [first.0, last.0]), past.bytes)
        };
        let description = json!({
            "structure": self.structure,
            "path": self.path,
            "base": self.base,
            "set": self.set,
            "model": self.model,
            "changes": self.changes,
            "scenario": {
                "name": scenario.name,
                "about": scenario.about,
                "seconds": scenario.seconds,
                "primary": scenario.primary,
                "window": scenario.window,
            },
            "seed": self.live.seed(),
            "tick_ms": self.tick_ms(),
            "open": self.path.is_none(),
            "limit": self.limit.map(|limit| limit as f64 * self.tick_ms() / 1000.0),
            "record": self.record,
            "kept_bytes": kept_bytes,
            "kept_most": KEPT_BYTES,
            "arena": world.arena,
            "things": world.things,
            "flies": simulation.creatures().len(),
            "body": scenario.body,
            "bodies": self.bodies_told(),
            "parts": parts,
            "fixed": body.fixed(),
            "inputs": inputs,
            "tether": simulation.tethered(),
            "unheard": simulation.creatures()[0].unheard(),
            "engineered": simulation.engineered(),
            "gauges": gauges,
            "window": self.gauges.window(),
            "terms": self.live.terms(),
            "fired": self.fired,
            "eras": self.eras,
            "kept": kept,
            "log": self.log,
            "error": self.error,
            "names": self.names,
            "snapshot": { "magic": MAGIC, "version": VERSION, "header": HEADER, "sections": sections },
        });
        *self.shared.description.lock().expect("no holder panics") = Arc::new(description);
    }

    fn gauges_told(&self) -> Vec<Value> {
        self.gauges
            .gauges()
            .iter()
            .map(|gauge| json!({ "name": gauge.name, "slot": gauge.slot, "neurons": gauge.neurons() }))
            .collect()
    }

    /// For each fly, how many parts its body is drawn as (the reduced body,
    /// which has none, gives the picture of its gait stand-in on the jointed
    /// body's). Their places are in a snapshot's `parts`, the flies' one
    /// after another.
    fn bodies_told(&self) -> Vec<usize> {
        let mut poses = Vec::new();
        self.live
            .simulation()
            .creatures()
            .iter()
            .map(|creature| {
                poses.clear();
                creature.body().poses(&mut poses);
                poses.len()
            })
            .collect()
    }

    /// Where the sections of a snapshot made now are.
    fn sections_told(&self) -> Vec<Value> {
        let simulation = self.live.simulation();
        // By the channel list, since before the first tick nothing has been
        // commanded or sensed yet.
        let channels = simulation.creatures()[0].fly().layout();
        layout(
            simulation.creatures().len(),
            simulation.world.things.len(),
            channels.actuator_count(),
            self.gauges.gauges().len(),
            channels.sensor_count(),
            self.bodies_told().iter().sum(),
        )
        .iter()
        .map(|section| {
            json!({
                "name": section.name,
                "offset": section.offset,
                "count": section.count,
                "width": section.width,
            })
        })
        .collect()
    }

    /// Keeps the snapshot of the tick just made, to be looked back at.
    fn keep(&mut self) {
        if !self.record {
            return;
        }
        let simulation = self.live.simulation();
        let tick = simulation.ticks();
        // A snapshot can be read only with the things and gauges there were
        // when it was made: a new era starts when those change.
        let names: Vec<&str> = simulation
            .world
            .things
            .iter()
            .map(|thing| thing.name.as_str())
            .collect();
        let shape = format!("{}\n{}", names.join("\n"), self.gauges.gauges().len());
        if self.shape.as_deref() != Some(shape.as_str()) {
            self.eras.push(json!({
                "from": tick,
                "things": simulation.world.things,
                "gauges": self.gauges_told(),
                "sections": self.sections_told(),
            }));
            self.shape = Some(shape);
        }
        let bytes = Arc::new(self.bytes(false, 0));
        let mut past = self.shared.past.lock().expect("no holder panics");
        let replaced = if let Some((last_tick, last_bytes)) = past.snapshots.back_mut()
            && *last_tick == tick
        {
            let old_len = last_bytes.len();
            *last_bytes = Arc::clone(&bytes);
            Some(old_len)
        } else {
            None
        };
        if let Some(old_len) = replaced {
            past.bytes = past.bytes - old_len + bytes.len();
            return;
        }
        past.bytes += bytes.len();
        past.snapshots.push_back((tick, bytes));
        while past.bytes > KEPT_BYTES {
            let Some((_, gone)) = past.snapshots.pop_front() else {
                break;
            };
            past.bytes -= gone.len();
        }
    }

    /// Makes a snapshot of things as they stand and leaves it for the view.
    fn publish(&self, running: bool) {
        let mut latest = self.shared.latest.lock().expect("no holder panics");
        if !latest.taken {
            latest.dropped += 1;
        }
        latest.bytes = Some(Arc::new(self.bytes(running, latest.dropped)));
        latest.taken = false;
    }

    /// A snapshot of things as they stand.
    fn bytes(&self, running: bool, dropped: u32) -> Vec<u8> {
        let simulation = self.live.simulation();
        let mut flies = Vec::with_capacity(simulation.creatures().len() * FLY.len());
        let mut parts: Vec<f32> = Vec::new();
        let mut poses = Vec::new();
        for creature in simulation.creatures() {
            poses.clear();
            creature.body().poses(&mut poses);
            parts.extend(poses.iter().flatten().map(|&value| value as f32));
            let state = creature.body().state();
            flies.extend(state.position.map(|value| value as f32));
            flies.extend([
                state.yaw as f32,
                state.pitch as f32,
                state.roll as f32,
                f32::from(u8::from(state.airborne())),
                state.proboscis as f32,
                state.leg_phase as f32,
                state.speed.hypot(state.side_speed) as f32,
                state.energy as f32,
                state.crop as f32,
            ]);
        }
        let mut things = Vec::with_capacity(simulation.world.things.len() * THING.len());
        for thing in &simulation.world.things {
            things.extend(thing.position.map(|value| value as f32));
            things.push(thing.amount.map_or(f32::NAN, |amount| amount as f32));
        }
        let narrow = |values: &[f64]| values.iter().map(|&value| value as f32).collect::<Vec<_>>();
        // Before the first tick nothing has been commanded or sensed yet.
        let layout = simulation.creatures()[0].fly().layout();
        let mut acted = narrow(simulation.acted(0));
        acted.resize(layout.actuator_count(), 0.0);
        let mut sensed = narrow(simulation.sensed(0));
        sensed.resize(layout.sensor_count(), 0.0);
        let mut rates = Vec::with_capacity(self.gauges.gauges().len() * 3);
        for index in 0..self.gauges.gauges().len() {
            rates.extend(self.gauges.rates(index).map(|rate| rate as f32));
        }
        let flags = u32::from(running)
            | (u32::from(self.time_up()) << 1)
            | (u32::from(self.error.is_some()) << 2)
            | (u32::from(self.pace == Pace::Fast) << 3);
        let header = Header {
            tick: simulation.ticks(),
            structure: self.structure,
            seconds: simulation.time(),
            factor: if running { self.factor as f32 } else { 0.0 },
            compute_ms: self.compute_ms as f32,
            spikes: self.gauges.spikes() as f32,
            dropped,
            flags,
            pace: match self.pace {
                Pace::Paused => 0.0,
                Pace::Times(times) => times as f32,
                Pace::Fast => -1.0,
            },
        };
        encode(
            &header,
            [&flies, &things, &acted, &rates, &sensed, &parts],
            simulation.creatures().len() as u32,
            simulation.world.things.len() as u32,
        )
    }

    fn run(mut self) {
        let tick = Duration::from_secs_f64(self.tick_ms() / 1000.0);
        let gap = Duration::from_secs_f64(1.0 / SNAPSHOTS);
        let mut due = Instant::now();
        let mut published = Instant::now();
        let mut described = Instant::now();
        let mut told = self.structure;
        // Whether a tick has been made that the description does not tell of.
        let mut stale = false;
        let shared = Arc::clone(&self.shared);
        loop {
            // What has been asked for since the last tick.
            let (requests, single) = {
                let mut inbox = shared.inbox.lock().expect("no holder panics");
                loop {
                    if inbox.stop {
                        return;
                    }
                    let idle = inbox.requests.is_empty()
                        && inbox.steps == 0
                        && (inbox.pace == Pace::Paused || self.error.is_some());
                    if !idle {
                        break;
                    }
                    if stale {
                        // Come to a stop: the description is brought up to it.
                        self.describe();
                        stale = false;
                    }
                    if self.pace != inbox.pace {
                        // Standing still, the pace asked for is still shown.
                        self.pace = inbox.pace;
                        self.publish(false);
                    }
                    inbox = shared
                        .wake
                        .wait_timeout(inbox, Duration::from_millis(200))
                        .expect("no holder panics")
                        .0;
                }
                if self.pace == Pace::Paused && inbox.pace != Pace::Paused {
                    // Starting again: no catching up on the time spent paused.
                    due = Instant::now();
                    self.recent.clear();
                }
                self.pace = inbox.pace;
                let single = inbox.steps > 0;
                if single {
                    inbox.steps -= 1;
                }
                (std::mem::take(&mut inbox.requests), single)
            };
            let asked = !requests.is_empty();
            for request in requests {
                self.answer(request);
            }
            let running = (single || self.pace != Pace::Paused) && self.error.is_none();
            if running {
                self.tick();
                if self.time_up() && self.noted != self.limit {
                    // The time it was to run for is up: stop there once. It
                    // can be run on from here.
                    self.noted = self.limit;
                    self.note("end", "the time it was set to run for is up");
                    self.structure += 1;
                    self.shared.inbox.lock().expect("no holder panics").pace = Pace::Paused;
                    self.pace = Pace::Paused;
                }
            }
            let now = Instant::now();
            let changed = self.structure != told;
            if changed || asked || now.duration_since(described) > Duration::from_millis(250) {
                self.describe();
                described = now;
                told = self.structure;
                stale = false;
            } else if running {
                stale = true;
            }
            let moving = running && !single && self.pace != Pace::Paused;
            if changed || asked || single || !moving || now.duration_since(published) >= gap {
                self.publish(moving);
                published = now;
            }
            if let (true, Pace::Times(times)) = (moving, self.pace) {
                due += tick.div_f64(times);
                let now = Instant::now();
                if due > now {
                    std::thread::sleep(due - now);
                } else {
                    // Behind: the world slows down. No tick is skipped and
                    // none is made up for.
                    due = now;
                }
            }
        }
    }
}
