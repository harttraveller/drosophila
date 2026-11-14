//! A whole fly: a brain, a harness and a clock, ticked, checkpointed, reset,
//! recorded and replayed.

mod common;

use common::{HARNESS, harness_graph_file};
use drosophila_core::data::GraphFile;
use drosophila_core::harness::{Condition, Harness, HarnessError, InputKind};
use drosophila_core::sim::body::{Body, Flat, Mode, ReducedBody};
use drosophila_core::sim::{Creature, Fly, Options, Recording, SimError, What};

struct World {
    file: GraphFile,
    harness: Harness,
    _directory: tempfile::TempDir,
}

fn world() -> World {
    let directory = tempfile::tempdir().unwrap();
    World {
        file: harness_graph_file(directory.path()),
        harness: Harness::from_json(HARNESS).unwrap(),
        _directory: directory,
    }
}

impl World {
    fn fly(&self, options: Options) -> Fly<f32> {
        Fly::new(&self.file, &self.harness, options).unwrap()
    }

    /// Sensor values with some channels set by name.
    fn sensors(&self, fly: &Fly<f32>, values: &[(&str, &str, f64)]) -> Vec<f64> {
        let mut sensors = vec![0.0; fly.layout().sensor_count()];
        for (channel, element, value) in values {
            sensors[fly.layout().slot(channel, element).unwrap()] = *value;
        }
        sensors
    }
}

fn value(fly: &Fly<f32>, actuators: &[f64], channel: &str, element: &str) -> f64 {
    actuators[fly.layout().slot(channel, element).unwrap()]
}

#[test]
fn a_tick_turns_sensor_values_into_actuator_values() {
    let world = world();
    let mut fly = world.fly(Options::default());
    assert_eq!((fly.ticks(), fly.time_ms(), fly.tick_ms()), (0, 0.0, 20.0));
    let blank = world.sensors(&fly, &[]);
    let sugar = world.sensors(&fly, &[("taste_labellum", "sugar", 1.0)]);

    let mut actuators = Vec::new();
    for _ in 0..10 {
        actuators = fly.tick(&blank).unwrap();
    }
    assert_eq!(actuators.len(), fly.layout().actuator_count());
    assert!(
        actuators.iter().all(|&value| value == 0.0),
        "silent at rest"
    );

    for _ in 0..25 {
        actuators = fly.tick(&sugar).unwrap();
    }
    assert!(value(&fly, &actuators, "proboscis_extend", "") > 0.3);
    assert_eq!((fly.ticks(), fly.time_ms()), (35, 700.0));

    // The wrong number of values is refused and nothing happens.
    assert!(matches!(
        fly.tick(&[1.0, 2.0]),
        Err(SimError::Harness(HarnessError::Sensors { found: 2, .. }))
    ));
    assert_eq!(fly.ticks(), 35);
}

#[test]
fn a_tick_must_be_a_whole_number_of_steps() {
    let world = world();
    let odd = Options {
        tick_ms: 20.05,
        ..Options::default()
    };
    assert!(matches!(
        Fly::<f32>::new(&world.file, &world.harness, odd),
        Err(SimError::Tick(_))
    ));
    let short = Options {
        tick_ms: 1.0,
        ..Options::default()
    };
    let mut fly = world.fly(short);
    fly.tick(&world.sensors(&fly, &[])).unwrap();
    assert_eq!((fly.time_ms(), fly.brain().step()), (1.0, 10));
}

#[test]
fn warm_up_discards_the_output_and_calibration_takes_rest() {
    let world = world();
    let mut fly = world.fly(Options::default());
    // A steady difference between the sides while the fly warms up.
    let biased = world.sensors(&fly, &[("flow_yaw", "left", 4.0)]);
    let turning = fly
        .tick(&biased)
        .and_then(|_| (0..40).try_fold(Vec::new(), |_, _| fly.tick(&biased)));
    assert!(value(&fly, &turning.unwrap(), "walk_turn", "") > 0.5);

    fly.reset(None).unwrap();
    fly.warm_up(1.0, &biased, true).unwrap();
    assert_eq!(fly.ticks(), 50);
    let after = fly.tick(&biased).unwrap();
    // The neuron fires regularly, so its count per tick alternates and the turn
    // command ripples around zero.
    assert!(
        value(&fly, &after, "walk_turn", "").abs() < 0.3,
        "the bias present at calibration is rest: {}",
        value(&fly, &after, "walk_turn", "")
    );
}

#[test]
fn reset_returns_to_time_zero_and_the_same_future() {
    let world = world();
    let mut fly = world.fly(Options {
        seed: 7,
        ..Options::default()
    });
    let sugar = world.sensors(&fly, &[("taste_labellum", "sugar", 1.0)]);
    let run = |fly: &mut Fly<f32>| -> (Vec<Vec<f64>>, u64) {
        let out = (0..30).map(|_| fly.tick(&sugar).unwrap()).collect();
        (out, fly.state_hash())
    };
    let first = run(&mut fly);
    fly.reset(None).unwrap();
    assert_eq!((fly.ticks(), fly.time_ms(), fly.seed()), (0, 0.0, 7));
    assert!(run(&mut fly) == first, "the same seed gives the same run");
    fly.reset(Some(8)).unwrap();
    assert_ne!(run(&mut fly).1, first.1, "another seed gives another");
}

#[test]
fn a_checkpoint_restores_the_brain_the_decoders_and_the_clock() {
    let world = world();
    let mut fly = world.fly(Options::default());
    let sugar = world.sensors(&fly, &[("taste_labellum", "sugar", 1.0)]);
    for _ in 0..20 {
        fly.tick(&sugar).unwrap();
    }
    let checkpoint = fly.checkpoint();
    let onward: Vec<Vec<f64>> = (0..20).map(|_| fly.tick(&sugar).unwrap()).collect();
    let hash = fly.state_hash();

    fly.restore(&checkpoint).unwrap();
    assert_eq!(fly.ticks(), 20);
    let again: Vec<Vec<f64>> = (0..20).map(|_| fly.tick(&sugar).unwrap()).collect();
    assert!(again == onward, "the decoders' filters came back too");
    assert_eq!(fly.state_hash(), hash);

    // A second fly of the same kind can take the checkpoint.
    let mut twin = world.fly(Options::default());
    twin.restore(&checkpoint).unwrap();
    let twin_onward: Vec<Vec<f64>> = (0..20).map(|_| twin.tick(&sugar).unwrap()).collect();
    assert!(twin_onward == onward, "a twin continues the same way");
}

#[test]
fn a_recording_replays_to_the_same_states_and_outputs() {
    let world = world();
    let mut fly = world.fly(Options {
        seed: 3,
        ..Options::default()
    });
    let blank = world.sensors(&fly, &[]);
    let sugar = world.sensors(&fly, &[("taste_labellum", "sugar", 1.0)]);
    let motion = world.sensors(
        &fly,
        &[("taste_labellum", "sugar", 0.5), ("flow_yaw", "left", 3.0)],
    );

    fly.record(10).unwrap();
    let mut outputs = Vec::new();
    fly.warm_up(0.2, &blank, true).unwrap();
    for _ in 0..25 {
        outputs.push(fly.tick(&sugar).unwrap());
    }
    fly.veto("jump", "", 400.0).unwrap();
    for _ in 0..22 {
        outputs.push(fly.tick(&motion).unwrap());
    }
    let recording = fly.finish_recording().unwrap();
    assert!(fly.recording().is_none());

    // The header says what it was made on, and the inputs are stored only where
    // they change.
    assert_eq!(
        (recording.seed, recording.ticks, recording.tick_ms),
        (3, 57, 20.0)
    );
    assert_eq!(
        (recording.kernel.as_str(), recording.precision),
        ("lazy", 32)
    );
    assert_eq!(recording.graph, world.file.id());
    assert_eq!(recording.harness, world.harness.id());
    assert_eq!(recording.model["weight"], 0.275);
    let frames: Vec<u64> = recording.frames.iter().map(|frame| frame.tick).collect();
    assert_eq!(frames, [0, 10, 35]);
    let marks: Vec<(u64, bool)> = recording
        .marks
        .iter()
        .map(|mark| (mark.tick, mark.what == What::Calibrate))
        .collect();
    assert_eq!(marks, [(10, true), (35, false)]);
    let hashed: Vec<u64> = recording.hashes.iter().map(|(tick, _)| *tick).collect();
    assert_eq!(hashed, [10, 20, 30, 40, 50, 57]);

    // Through JSON and back, on a second fly: the same outputs, tick for tick.
    let text = recording.to_json();
    let read = Recording::from_json(&text).unwrap();
    assert!(read == recording, "JSON keeps every value exactly");
    let mut other = world.fly(Options::default());
    let replayed = other.replay(&read).unwrap();
    assert_eq!(replayed.len(), 57);
    assert!(
        replayed[10..] == outputs[..],
        "the same outputs, tick for tick"
    );
    assert_eq!(other.state_hash(), fly.state_hash());
    assert_eq!(other.seed(), 3, "the replay takes the recording's seed");
}

#[test]
fn a_recording_starts_fresh_and_is_refused_on_anything_else() {
    let world = world();
    let mut fly = world.fly(Options::default());
    let sugar = world.sensors(&fly, &[("taste_labellum", "sugar", 1.0)]);
    fly.tick(&sugar).unwrap();
    assert!(matches!(fly.record(10), Err(SimError::NotFresh)));
    fly.reset(None).unwrap();
    fly.record(10).unwrap();
    for _ in 0..30 {
        fly.tick(&sugar).unwrap();
    }
    let recording = fly.finish_recording().unwrap();

    let refused = |options: Options, word: &str| {
        let error = world.fly(options).replay(&recording).unwrap_err();
        assert!(
            matches!(&error, SimError::Recording(message) if message.contains(word)),
            "{error}"
        );
    };
    refused(
        Options {
            condition: Condition::BlankInput,
            ..Options::default()
        },
        "condition",
    );
    refused(
        Options {
            tick_ms: 10.0,
            ..Options::default()
        },
        "tick",
    );
    let mut model = Options::default();
    model.model.weight = 0.2;
    refused(model, "model");
    let error = Fly::<f64>::new(&world.file, &world.harness, Options::default())
        .unwrap()
        .replay(&recording)
        .unwrap_err();
    assert!(matches!(&error, SimError::Recording(message) if message.contains("precision")));

    // A recording that was tampered with is caught at the next state hash.
    let mut tampered = recording.clone();
    tampered.frames[0].sensors = world.sensors(&fly, &[("taste_labellum", "sugar", 0.2)]);
    let error = world.fly(Options::default()).replay(&tampered).unwrap_err();
    assert!(
        matches!(error, SimError::Diverged { tick: 10, .. }),
        "{error}"
    );

    // So is a run in which the brain was changed behind the recording's back.
    let mut silenced = world.fly(Options::default());
    silenced.brain_mut().set_silenced(2, true).unwrap();
    silenced.brain_mut().set_silenced(3, true).unwrap();
    assert!(matches!(
        silenced.replay(&recording),
        Err(SimError::Diverged { .. })
    ));
    assert!(Recording::from_json("{}").is_err());
}

#[test]
fn a_control_condition_runs_on_a_control_graph() {
    let world = world();
    let sugar = |fly: &Fly<f32>| world.sensors(fly, &[("taste_labellum", "sugar", 1.0)]);
    let feed = |options: Options| {
        let mut fly = world.fly(options);
        let given = sugar(&fly);
        let mut out = Vec::new();
        for _ in 0..30 {
            out = fly.tick(&given).unwrap();
        }
        (value(&fly, &out, "proboscis_extend", ""), fly.condition())
    };
    let (intact, condition) = feed(Options::default());
    assert!(intact > 0.3 && condition == Condition::Intact);
    for condition in [Condition::BlankInput, Condition::EdgesRemoved] {
        let (response, reported) = feed(Options {
            condition,
            ..Options::default()
        });
        assert_eq!(response, 0.0, "{}", condition.name());
        assert_eq!(reported, condition);
    }
}

/// A sense written as a function reaches the brain through `drive`: input on
/// neurons beside the harness's, which adds to it and is recorded.
#[test]
fn direct_input_adds_to_the_harness_and_is_recorded() {
    let world = world();
    let mut fly = world.fly(Options::default());
    let blank = world.sensors(&fly, &[]);
    // Row 0 is the left DNa02, the neuron the turn is read from.
    let left = [0u32];
    let turn = |fly: &mut Fly<f32>, sensors: &[f64]| {
        let mut out = Vec::new();
        for _ in 0..25 {
            out = fly.tick(sensors).unwrap();
        }
        value(fly, &out, "walk_turn", "")
    };

    fly.record(10).unwrap();
    assert_eq!(turn(&mut fly, &blank), 0.0);
    // 8 mV is 1 mV over the gap: about 23 spikes per second, under full scale.
    fly.drive(InputKind::Current, &left, 8.0).unwrap();
    let alone = turn(&mut fly, &blank);
    assert!(alone > 0.3, "{alone}");
    // With the harness also driving the same neuron, the two add.
    let motion = world.sensors(&fly, &[("flow_yaw", "left", 2.0)]);
    assert!(turn(&mut fly, &motion) > alone + 0.2);
    fly.drive(InputKind::Current, &left, 0.0).unwrap();
    assert!(
        turn(&mut fly, &blank) < 0.01,
        "the decoder's filter runs down"
    );
    let recording = fly.finish_recording().unwrap();
    assert_eq!(recording.marks.len(), 2);
    world.fly(Options::default()).replay(&recording).unwrap();
    // The same replay one tick at a time gives the same values.
    let whole = world.fly(Options::default()).replay(&recording).unwrap();
    let mut stepped = world.fly(Options::default());
    let mut replay = stepped.start_replay(&recording).unwrap();
    let mut ticks = Vec::new();
    while let Some(actuators) = stepped.step_replay(&mut replay).unwrap() {
        ticks.push(actuators);
    }
    assert!(ticks == whole && ticks.len() == 100);
    assert!(stepped.step_replay(&mut replay).unwrap().is_none());

    // A reset removes it; blank input does not deliver it; nonsense is refused.
    fly.drive(InputKind::Current, &left, 12.0).unwrap();
    fly.reset(None).unwrap();
    assert_eq!(turn(&mut fly, &blank), 0.0);
    let mut blanked = world.fly(Options {
        condition: Condition::BlankInput,
        ..Options::default()
    });
    blanked.drive(InputKind::Current, &left, 12.0).unwrap();
    assert_eq!(turn(&mut blanked, &blank), 0.0);
    assert!(fly.drive(InputKind::Current, &[1_000_000], 1.0).is_err());
    assert!(fly.drive(InputKind::Rate, &left, -1.0).is_err());
    // A negative current is allowed: it holds a neuron down against other input.
    fly.reset(None).unwrap();
    fly.drive(InputKind::Current, &left, -50.0).unwrap();
    assert_eq!(turn(&mut fly, &motion), 0.0);
}

/// A readout written as a function gets its spikes through `watch`.
#[test]
fn a_watched_group_reports_its_spikes_each_tick() {
    let world = world();
    let mut fly = world.fly(Options::default());
    let sugar = world.sensors(&fly, &[("taste_labellum", "sugar", 1.0)]);
    // Row 6 is the motor neuron MN9.
    let motor = [6u32];
    let both = fly.watch(&[0, 1]).unwrap();
    let feeding = fly.watch(&motor).unwrap();
    assert_eq!((both, feeding), (0, 1));
    assert_eq!(fly.watched(feeding), Some(0.0));
    assert_eq!(fly.watched(7), None);

    let mut spikes = 0.0;
    let mut out = Vec::new();
    for _ in 0..25 {
        out = fly.tick(&sugar).unwrap();
        spikes += fly.watched(feeding).unwrap();
    }
    assert!(spikes > 10.0, "{spikes}");
    // The harness's own decoders still read what they read before.
    assert!(value(&fly, &out, "proboscis_extend", "") > 0.3);

    // A checkpoint carries the watches; a fly that never watched takes them on.
    let checkpoint = fly.checkpoint();
    let onward = fly.tick(&sugar).unwrap();
    let count = fly.watched(feeding);
    let mut twin = world.fly(Options::default());
    twin.restore(&checkpoint).unwrap();
    assert!(twin.tick(&sugar).unwrap() == onward);
    assert_eq!(twin.watched(feeding), count);
    assert!(fly.watch(&[1_000_000]).is_err());
    assert_eq!(fly.watched(2), None, "a refused group is not added");
}

/// A fly with a body: the body's senses reach the brain, and the body does what
/// the brain asks. In the small test harness the motor neuron that extends the
/// proboscis also fires the jump.
#[test]
fn a_creature_feeds_and_jumps_and_lands() {
    let world = world();
    let fly = world.fly(Options::default());
    let body = ReducedBody::new(fly.layout(), [0.0, 0.0, 0.0], 0.0);
    let mut creature = Creature::new(fly, body);
    assert_eq!(creature.unheard(), ["leg_contact", "ommatidium"]);
    assert!(
        creature
            .engineered()
            .iter()
            .any(|part| part.contains("leg_contact"))
    );
    assert!(creature.hear("no_such_channel", false).is_err());
    assert!(
        creature.hear("walk_forward", false).is_err(),
        "an actuator is not a sense"
    );

    let ground = Flat(0.0);
    let blank = world.sensors(creature.fly(), &[]);
    let sugar = world.sensors(creature.fly(), &[("taste_labellum", "sugar", 1.0)]);
    let start = creature.state_hash();
    creature.fly_mut().record(10).unwrap();
    for _ in 0..5 {
        creature.tick(&blank, &ground).unwrap();
    }
    assert_eq!(creature.body().state().mode, Mode::Ground);

    // What the brain was given: the body's own senses laid over the world's, with
    // the quiet channel at zero although the body reports every leg down.
    let layout = creature.fly().layout().clone();
    let given = creature.fly().recording().unwrap().frames[0]
        .sensors
        .clone();
    assert_eq!(given[layout.slot("leg_contact", "LF").unwrap()], 0.0);
    assert_eq!(given[layout.slot("energy", "").unwrap()], 1.0);
    assert_eq!(
        given[layout.slot("walk_drive", "").unwrap()],
        0.0,
        "the body supplies no urge to walk"
    );
    assert!((given[layout.slot("leg_load", "LF").unwrap()] - 1.0 / 6.0).abs() < 1e-12);

    let mut airborne = false;
    for _ in 0..40 {
        creature.tick(&sugar, &ground).unwrap();
        airborne |= creature.body().state().airborne();
    }
    let state = creature.body().state();
    assert!(state.proboscis > 0.3, "{}", state.proboscis);
    assert!(
        airborne && state.jumps >= 1,
        "the jump the brain asked for happened"
    );

    // Nothing commands the wings, so the jump is a hop: it comes down, and
    // without sugar it stays.
    for _ in 0..150 {
        creature.tick(&blank, &ground).unwrap();
    }
    let state = creature.body().state();
    assert!(state.mode == Mode::Ground && state.landings >= 1 && state.proboscis < 0.01);

    // Switched on, the quiet channel reaches the brain.
    creature.hear("leg_contact", true).unwrap();
    assert_eq!(creature.unheard(), ["ommatidium"]);
    assert_ne!(creature.state_hash(), start);
    creature.reset(None).unwrap();
    assert_eq!(creature.state_hash(), start);
    assert!(matches!(
        creature.tick(&[0.0; 3], &ground),
        Err(SimError::Harness(_))
    ));
}
